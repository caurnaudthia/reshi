//! contains utilities for the automation of application of EXIF data from Crown and Flint onto
//! images via exiftool

// imports
use clap::{Args, Subcommand, ArgAction};
use log::{error, warn, info, debug, trace};
use std::process::{Command};
use std::error::Error;
use walkdir::DirEntry;
use fancy_regex::Regex;
use std::fs::{File, remove_file};
use std::io::{prelude::*, BufWriter};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

// const regex
const DEFAULT_DATABASE_QUERY: &str = r".*\.json$";

const IMAGE_PREFIX_QUERY: &str = r"[^0-9]*(?=[0-9][0-9])";
const JSON_PREFIX_QUERY: &str = "(?<=\"SourceFile\": \")[^0-9]*(?=[0-9]+\\..*\")";
const JSON_TYPE_QUERY_1: &str = "(?<=\"SourceFile\": \"";
const JSON_TYPE_QUERY_3: &str = "[0-9][0-9]\\.).*(?=\")";

/// Makes a batch of exif substitutions. Default operation: Operate on cwd.
#[derive(Args, Debug)]
pub struct ExifBatch { /// process roll or sheetfilm? default: roll
    #[command(subcommand)]
    mode: Option<ExifBatchMode>,
    /// file type to operate on? default: dng
    #[arg(short, long, default_value_t = String::from("dng"))]
    typ: String, /// recursive directories?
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
    Sheet,
}


/// argument struct for rollfilm mode
#[derive(Args, Debug, Clone)]
struct RollArgs {
    #[arg(short, long, default_value_t = String::from(DEFAULT_DATABASE_QUERY))]
    database_query: String,
}

const DEFAULT_MODE: LazyLock<ExifBatchMode> = LazyLock::new(|| {
    return ExifBatchMode::Roll(RollArgs {
        database_query: String::from(DEFAULT_DATABASE_QUERY)
    })
});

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
        let dir: &Path = bind.as_path();
        debug!("Parsed working directory: {dir:#?}");

        let mut scripts: Vec<super::ExecutableScript> = Vec::new();

        fn queue_exif(scripts: &mut Vec<super::ExecutableScript>, meta: &Path, parent: &Path) -> super::DynResult<()> {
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
            Ok(())
        }

        match &mode {
            ExifBatchMode::Roll(args) => {
                debug!("processing metadata search with query {}", &args.database_query);
                let metadata_files = super::match_files(
                    dir, 
                    &args.database_query, 
                    self.recurse, 
                    self.hidden);
                let image_finder: Regex = Regex::new(format!(r"[^0-9]*[0-9][0-9]\.{}", &self.typ).as_str())?;
                let prefix_finder: Regex = Regex::new(IMAGE_PREFIX_QUERY)?;

                debug!("iterating metadata files...");
                for mer in metadata_files {
                    let mef: DirEntry = mer?;
                    let meta: &Path = &mef.path();
                    let parent: &Path = &meta.parent().unwrap();

                    trace!("checking metadata quantity,,,");
                    let qty: usize = super::match_files(
                        parent,
                        DEFAULT_DATABASE_QUERY,
                        false, self.hidden) .len();
                    if qty > 1 {
                        warn!("more than one ({qty}) json detected at {:?}", parent);
                    }

                    debug!("collecting image filepaths,,,");
                    let images: Vec<PathBuf> = super::match_files(
                        parent, 
                        format!(".*\\.{}", &self.typ).as_str(), 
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

                    super::sed(meta, JSON_PREFIX_QUERY, prefix.as_str())?;
                    
                    super::sed(
                        meta, 
                        format!("{}{}{}", 
                            JSON_TYPE_QUERY_1,
                            prefix,
                            JSON_TYPE_QUERY_3).as_str(),
                        &self.typ)?;
                    

                    queue_exif(&mut scripts, meta, parent)?;
                }
            }
            ExifBatchMode::Sheet => {
            }
        }

        info!("beginning await for metadata files...");
        for mut script in scripts {
            let _ = script.process.wait().expect("failed to wait for child");
            debug!("removing script at: {}...", script.script.to_str().unwrap());
            remove_file(&script.script)?;
        }
        Ok(())
    }
    fn display(&self) -> &str { return "exif"; }
}
