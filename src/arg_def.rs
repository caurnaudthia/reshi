//! simple module that contains the macro manifest for the main module.

/// recursive macro that allows for the definition of a command line interface similar to the
/// mainline `reshi` executable.
#[macro_export]
macro_rules! define_cli {
    ($($element: ident: $obj: ty),*) => {
        use $crate::executable::debug_utilities;
        define_cli!($($element: $obj; false,)* 
            Pad: debug_utilities::Pad; true,
            Count: debug_utilities::Count; true,
            Match: debug_utilities::Match; true,
            Sed: debug_utilities::Sed; true,
            Grep: debug_utilities::Grep; true);
    };
    ($($element: ident: $obj: ty; $hidden: expr),*) => {
        use clap::{Parser, Subcommand};

        #[derive(Subcommand, Debug)]
        enum Commands {
            $(
                #[command(hide=$hidden)]
                $element($obj),)*
        }

        #[derive(Parser)]
        #[command(version)]
        struct Cli {
            /// executable to run
            #[command(subcommand)]
            command: Commands,
        }

        impl Cli {
            fn exe(&self) -> $crate::util::DynResult<()> {
                colog::init();
                log::info!("logging initialized!");

                log::debug!("matching {:#?}", &self.command);
                match &self.command {
                    $(Commands::$element(exe) => $crate::executable::execute(exe)?),*
                }
                Ok(())
            }
        }
    }
}
