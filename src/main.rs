use std::env;
use std::process;

use image4numworks::{NumImageFormat, file_to_num_image, save_numworks_image};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Not enough arguments!");
        eprintln!("Use `./image4numworks.exe <image_name> <optional : format>`");
        eprintln!("Available modes :");
        eprintln!(" -`1` : Simple mode - use a flag for transparent pixels");
        eprintln!(" -`2` : Simple2 mode - use a reserved color for transparent pixels (default mode)");
        eprintln!(" -`3` : SimpleWhithoutAlpha mode - no transparent pixels");
        eprintln!(" -`4` : PrototypeRow mode - stored as rect of row");
        eprintln!(" -`5` : CompressedRow mode - stored as rect of row, but take less space without loss");
        process::exit(1);
    }

    let config = parse_args(&args);

    let data = file_to_num_image(&config.path, config.mode).unwrap_or_else(|e | {
        eprintln!("Error during convesrion  :");
        eprintln!("{e}");
        process::exit(1);
    });

    save_numworks_image(data, &config.output).unwrap_or_else(|e| {
        eprintln!("Error while saving the image :");
        eprintln!("{e}");
        process::exit(1)
    });

    println!("Process completed successfully!")
}

struct Config {
    path: String,
    mode: NumImageFormat,
    output: String,
}

fn parse_args(args: &[String]) -> Config {
    if args.len() == 2 {
        println!("Use Simple2 mode by default");
        Config {
            path: args[1].clone(),
            output : format!("{}.nat", args[1]),
            mode: NumImageFormat::Simple2,
        }
    }
    else if args.len() == 3 {
        let mode: NumImageFormat = match args[2].as_str() {
            "1" => NumImageFormat::Simple,
            "2" => NumImageFormat::Simple2,
            "3" => NumImageFormat::SimpleWhithoutAlpha,
            "4" => NumImageFormat::PrototypeRow,
            "5" => NumImageFormat::CompressedRow,
            _ => {
                println!("Unsupported mode, use Simple2 mode.");
                NumImageFormat::Simple2
            }
        };
        Config {
            path: args[1].clone(),
            output : format!("{}.nat", args[1]),
            mode: mode
        }
    }
    else {
        let mode: NumImageFormat = match args[2].as_str() {
            "1" => NumImageFormat::Simple,
            "2" => NumImageFormat::Simple2,
            "3" => NumImageFormat::SimpleWhithoutAlpha,
            "4" => NumImageFormat::PrototypeRow,
            "5" => NumImageFormat::CompressedRow,
            _ => {
                println!("Unsupported mode, use Simple2 mode.");
                NumImageFormat::Simple2
            }
        };
        Config {
            path: args[1].clone(),
            output : format!("{}.nat", args[3]),
            mode: mode
        }
    }
}
