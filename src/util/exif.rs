//! contains utilities for the automation of application of EXIF data from Crown and Flint onto
//! images via exiftool

// imports
use clap::{Args, Subcommand, ArgAction};
use log::{error, warn, info, debug, trace};
use std::process::{Command, Child};
use std::error::Error;
use walkdir::DirEntry;
use fancy_regex::Regex;
use std::fs::{File, remove_file, rename, exists};
use std::io::{prelude::*, BufWriter};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

// const args
const RF_DEF_TYP: &str = "dng";

const SF_DEF_TYP: &str = "tif";
const SF_DEF_ARCHIV: &str = "zip";
const SF_DEF_OVER: bool = false;
const SF_DEF_OVER_ACT: ArgAction = ArgAction::SetTrue;
const SF_DEF_DESTROY: bool = false;
const SF_DEF_DESTROY_ACT: ArgAction = ArgAction::SetTrue;

// const gen
const SF_DEF_JSON: &str = "film.json";

// const regex
// args
const RF_DEF_DB_EX_QUERY: &str = r".*\.json$";

const SF_DEF_NAME_EX_QUERY: &str = r"S[0-9A-F]{2}-h0x[0-9A-F][a-f](\+*|-*)\.";
// code
const RF_IMG_PREFIX_QUERY: &str = r"[^0-9]*(?=[0-9]{2})";
const RF_JSON_PREF_QUERY: &str = "(?<=\"SourceFile\": \")[^0-9]*(?=[0-9]+\\..*\")";
const RF_JSON_TYP_QUERY_1: &str = "(?<=\"SourceFile\": \"";
const RF_JSON_TYP_QUERY_3: &str = "[0-9]{2}\\.).*(?=\")";

const SF_JSON_QUERY: &str = "(?<=\"SourceFile\": \").*\\..*(?=\")";

// const mode
const DEFAULT_MODE: LazyLock<ExifBatchMode> = LazyLock::new(|| {
    return ExifBatchMode::Roll(RollArgs {
        database_query: String::from(RF_DEF_DB_EX_QUERY),
        typ: String::from(RF_DEF_TYP)
    })
});

/// Makes a batch of exif substitutions. Default operation: Operate on cwd.
#[derive(Args, Debug)]
pub struct ExifBatch { /// process roll or sheetfilm? default: roll
    #[command(subcommand)]
    mode: Option<ExifBatchMode>,
    /// recursive directories?
    #[arg(short, long, default_value_t = false, action = ArgAction::SetTrue)]
    recurse: bool,
    /// hidden files?
    #[arg(long, default_value_t = false, action = ArgAction::SetTrue)]
    hidden: bool,
    /// directory to process. Default: cwd.
    dir: Option<PathBuf>,
}

/// specifies two modes of operation for `ExifBatch`
#[derive(Subcommand, Debug, Clone)]
enum ExifBatchMode {
    /// operate on rollfilm (format xYY.z where x is some prefix, Y is a padded integer, and z is
    /// some image file type, with one `.json per folder`.
    Roll(RollArgs),
    /// operate on sheetfilm (format x.z where x is some name, z isi some image file type, with
    /// equal number of corresponding .zip files to the images.
    Sheet(SheetArgs),
}


/// argument struct for rollfilm mode
#[derive(Args, Debug, Clone)]
struct RollArgs {
    /// regex search pattern to find database files. Default: .*\.json$
    #[arg(short, long, default_value_t = String::from(RF_DEF_DB_EX_QUERY))]
    database_query: String,
    /// image file type to match for. Default: dng
    #[arg(short, long, default_value_t = String::from(RF_DEF_TYP))]
    typ: String,
}

/// argument struct for sheetfilm mode
#[derive(Args, Debug, Clone)]
struct SheetArgs {
    /// regex search pattern to find sheet frames. Default: S[0-9A-F]{2}-h0x[0-9A-F][a-f](\+*|-*)(?=\.)
    #[arg(short, long, default_value_t = String::from(SF_DEF_NAME_EX_QUERY))]
    extraction_query: String,
    /// image file type to match for. Default: tif
    #[arg(short, long, default_value_t = String::from(SF_DEF_TYP))]
    typ: String,
    /// archive file type to match for. Default: zip
    #[arg(short, long, default_value_t = String::from(SF_DEF_ARCHIV))]
    archiv: String,
    /// overwrite metadata files from archives? Default: false
    #[arg(short, long, default_value_t = SF_DEF_OVER, action = SF_DEF_OVER_ACT)]
    overwrite: bool,
    /// destroy archives once complete? Default: false
    #[arg(short, long, default_value_t = SF_DEF_DESTROY, action = SF_DEF_DESTROY_ACT)]
    destroy: bool,
}


impl super::Utility for ExifBatch {
    /// executes this utility.
    fn exec(&self) -> super::DynResult<()> {
        info!("Welcome to ExifBatch");
        trace!("Running on {self:#?}");
        debug!("processing mode of execution");
        let def: &ExifBatchMode = &*DEFAULT_MODE;
        let mode: &ExifBatchMode = &self.mode.clone().unwrap_or(def.clone());
        debug!("process complete, mode: {mode:#?}");
        let bind: PathBuf = self.dir.clone().unwrap_or(super::get_cwd());
        let dir: &Path = &bind;
        debug!("Parsed working directory: {dir:#?}");

        match mode {
            ExifBatchMode::Roll(args) => {
                info!("Mode selected: Rollfilm");
                debug!("processing metadata search with query {}", &args.database_query);
                let metadata_files = super::match_files(
                    dir, 
                    &args.database_query, 
                    self.recurse, 
                    self.hidden);
                if metadata_files.len() == 0 {
                    error!("no metadata files found!");
                    return Err("nothing to operate!".into());
                }

                // declare regexes used
                let image_finder: Regex = Regex::new(format!(r"[^0-9]*[0-9][0-9]\.{}", &args.typ).as_str())?;
                let prefix_finder: Regex = Regex::new(RF_IMG_PREFIX_QUERY)?;

                let mut scripts: Vec<super::ExecutableScript> = Vec::new();

                debug!("iterating metadata files...");
                for mer in metadata_files {
                    let mef: DirEntry = mer?;
                    let meta: &Path = &mef.path();
                    let parent: &Path = &meta.parent().unwrap();

                    debug!("current metadata file: {:?}", meta);

                    trace!("checking metadata quantity,,,");
                    let qty: usize = super::match_files(
                        parent,
                        RF_DEF_DB_EX_QUERY,
                        false, self.hidden) .len();
                    if qty > 1 {
                        warn!("more than one ({qty}) json detected at {:?}", parent);
                    }

                    debug!("collecting image filepaths,,,");
                    let images: Vec<PathBuf> = super::match_files(
                        parent, 
                        format!(".*\\.{}", &args.typ).as_str(), 
                        false, 
                        self.hidden)
                            .into_iter()
                            .filter_map(|e| Some(e.unwrap().into_path()))
                            .filter(|e| image_finder.is_match(e.file_name().unwrap()
                                    .to_str().unwrap())
                                .unwrap())
                            .collect::<Vec<PathBuf>>();
                    debug!("\t{:?}", images);
                    if images.len() == 0 {
                        error!("input failure!");
                        return Err::<(), Box<dyn Error>>("no matching image files for type specified found".into());
                    }

                    debug!("collecting and computing mode of filepath prefixes,,,");
                    let prefix: String = super::mode_string_vec(
                            &images.clone().into_iter()
                            .filter_map(|e| {
                                Some(String::from(
                                    prefix_finder.find(
                                        e.file_name().unwrap()
                                            .to_str().unwrap())
                                    .unwrap().unwrap()
                                    .as_str()
                                ))
                            })
                            .collect::<Vec<_>>()
                        );
                    debug!("\t{}", prefix);

                    debug!("overwriting metadata prefixes...");
                    super::sed(meta, RF_JSON_PREF_QUERY, prefix.as_str())?;
                    
                    debug!("overwriting metadata types...");
                    super::sed(
                        meta, 
                        format!("{}{}{}", 
                            RF_JSON_TYP_QUERY_1,
                            prefix,
                            RF_JSON_TYP_QUERY_3).as_str(),
                        &args.typ)?;
                    
                    debug!("adding current metadata file to proccess queue...");
                    debug!("generating temporary script file...");
                    let mut temp_f: PathBuf = parent.to_path_buf();
                    let temp: String = format!(".{}_temp.zsh", meta.file_stem().unwrap().to_str().unwrap());
                    trace!("filename: \"{}\"", temp);
                    temp_f.push(temp);

                    debug!("writing to temporary script file: {}...", temp_f.to_str().unwrap());
                    let mut w: BufWriter<File> = BufWriter::new(File::create(&temp_f)?);
                    let mut pir: PathBuf = parent.to_path_buf();
                    pir.push("*");

                    writeln!(w, "exiftool -overwrite_original -json=\"{}\" *", meta.to_str().unwrap())?;

                    w.flush()?;
                    debug!("finished writing to temporary script file: {}", temp_f.to_str().unwrap());

                    debug!("executing temporary script: {}...", temp_f.to_str().unwrap());
                    scripts.push(super::ExecutableScript {
                        process: Command::new("zsh")
                            .arg(&temp_f)
                            .spawn()
                            .expect("failed to start exiftool"),
                        script: temp_f
                    });
                }

                info!("beginning await for metadata files...");
                for mut script in scripts {
                    let _ = script.process.wait().expect("failed to wait for child");
                    debug!("removing script at: {}...", script.script.to_str().unwrap());
                    remove_file(&script.script)?;
                }
            }

            ExifBatchMode::Sheet(args) => {
                info!("Mode selected: Sheetfilm");
                debug!("processing file hunting regex...");
                let sheet_query: String = format!(r"{}{}", &args.extraction_query, &args.typ);

                debug!("processing sheet search with query {}...", &sheet_query);
                let sheets = super::match_files(
                    dir,
                    &sheet_query.as_str(),
                    self.recurse,
                    self.hidden);
                if sheets.len() == 0 {
                    error!("no sheets detected!!");
                    return Err("no files found".into());
                }

                let mut children: Vec<Child> = Vec::new();

                debug!("iterating sheet files...");
                for shen in sheets {
                    let shefi: DirEntry = shen?;
                    let sheet: &Path = &shefi.path();
                    let parent: &Path = &sheet.parent().unwrap();

                    debug!("current sheet file: {:?}", sheet);
                    let sheet_code: &str = &sheet.file_stem().unwrap()
                                                    .to_str().unwrap();

                    debug!("determining metadata source...");
                    let mut meta: PathBuf = PathBuf::from(parent);
                    let meta_exists: &bool = &meta.exists();
                    meta.push(format!("{}.json", sheet_code));
                    let mut archive: PathBuf = PathBuf::from(parent);
                    let archiv_exists: bool = exists(&archive)?;
                    archive.push(format!("{}.{}", sheet_code, SF_DEF_ARCHIV));
                    debug!("(meta, archive) = ({meta:?}, {archive:?})");
                    debug!("(meta_exists, archiv_exists) = ({meta_exists}, {archiv_exists})");

                    if !meta_exists && !archiv_exists {
                        error!("matching metadata for sheet code {sheet_code} does not exist, skipping!!!");
                        break;
                    }

                    if (*meta_exists && archiv_exists && args.overwrite)
                        || (!meta_exists && archiv_exists) {
                            debug!("zip extraction necessary... extricating...");
                            let temp_meta: PathBuf = super::snipe_file(&archive, SF_DEF_JSON, args.overwrite)?;
                            rename(&temp_meta, &meta)?;
                            meta = temp_meta;
                            if args.destroy {
                                debug!("zip extraction complete and configured to destroy... destroying...");
                                remove_file(&archive)?;
                            }
                    }
                    debug!("metadata source acquired at: {:?}", &meta);

                    debug!("patching metadata...");
                    super::sed(
                        &meta, 
                        SF_JSON_QUERY, 
                        sheet.file_name().unwrap()
                            .to_str().unwrap()
                    )?;

                    debug!("queueing sheet...");
                    children.push(
                        Command::new("exiftool")
                            .arg("-overwrite_original")
                            .arg("-json")
                            .arg(&meta)
                            .arg(&sheet)
                            .spawn()
                            .expect("failed to start exiftool")
                    );
                }

                info!("beinning await for final completion...");
                for mut child in children {
                    let _ = child.wait().expect("failed to wait for child");
                }
            }
        }

        Ok(())
    }
    fn display(&self) -> &str { return "exif"; }
}
