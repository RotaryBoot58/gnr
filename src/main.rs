extern crate file_format;

use std::env::args;
use std::fs::{read_dir, DirEntry, ReadDir};
use std::path::{Path, PathBuf};
use file_format::FileFormat;

fn main() -> std::io::Result<()> {
    let mut directory: String;

    let mut args = args().skip(1);
    while let Some(arg) = args.next() {
        match &arg[..] {
            "-h" | "--help" => {
                println!("Versão");
            },
            "-d" | "--directory" => {
                if let Some(arg_directory) = args.next() {
                    directory = arg_directory;
                    println!("{}", directory)
                } else {
                    panic!("No value specified for parameter --config.");
                }
            }
            _ => {
                if arg.starts_with('-') {
                    println!("Unkown argument {}", arg);
                } else {
                    println!("Unkown positional argument {}", arg);
                }
            }
        }
    }

    let path: ReadDir = read_dir("/home/rotary/tmp").expect("Directory is not acessible or does not exist");
    /* let _tmp = canonicalize("/home/rotary/tmp"); */

    Ok(get_files(path))
}

fn get_files(dir: ReadDir) {
    let mut file_list: Vec<Result<DirEntry, std::io::Error>> = vec![];

    for file in dir {

        if Path::is_file(&file.as_ref().unwrap().path()) == true {
            file_list.push(file);
        }

    }

    let _ = rename_files(file_list);
}

fn rename_files(file_list: Vec<Result<DirEntry, std::io::Error>>) -> std::io::Result<()> {

    for file in file_list {
        let fmt = FileFormat::from_file(file.as_ref().unwrap().path())?;

        if fmt.extension() == "webp" {
            renamer(file.as_ref().unwrap().path(), fmt.extension());
        } else if fmt.extension() == "png" {
            /* println!("{:?}", "png"); */
        } else if fmt.extension() == "jpg" {
            /* println!("{:?}", "jpg"); */
        } else if fmt.extension() == "jpeg" {
            /* println!("{:?}", "jpeg"); */
        } 
    }

    Ok(())
}

fn renamer(file: PathBuf, extension: &str) {
    print!("{:?}, {}", file, extension);
    /* rename(file, "penis.txt"); */
}