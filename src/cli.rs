#![allow(dead_code)]
use std::env;

#[derive(Default, Debug)]
pub struct Parameters {
    directory: String,
    name: Option<String>,
}

impl Parameters {
    fn change_name_value(&mut self, value: String) {
        self.name = Some(String::from(value));
    }
    fn change_directory_value(&mut self, value: String) {
        self.directory = String::from(value);
    }
}

pub fn main_cli() /* -> self::Parameters */{
    let mut _args = env::args().skip(1);
    let mut _params = Parameters { directory: "".to_string(), name: Some("random".to_string()) };

    dbg!(_args);

    // while let Some(arg) = args.next() {
    //     match &arg[..] {
    //         "-h" | "--help" => print_help(),
    //         "-v" | "--version" => println!("{:?}", env::var("CARGO_MANIFEST_DIR")),
    //         "-d" | "--directory" => {
    //             let directory_arg: String = args.next().expect("You must specify a directory");
    //             if directory_arg.chars().last().unwrap() == '/' {
    //                 params.change_directory_value(String::from(directory_arg));
    //             } else {
    //                 panic!("The directory does not exists, did you forget to add a trailing slash at the end?.");
    //             }
    //         },
    //         "-n" | "--name" => {
    //             let name_arg: String = args.next().expect("You must specify a name type");
    //             if name_arg == "random" {
    //                 params.change_name_value(String::from(name_arg));
    //             } else if name_arg == "numbers" {
    //                 params.change_name_value(String::from(name_arg));
    //             } else {
    //                 panic!("The specified name type does not exists");
    //             }
    //         },
    //         _ => {
    //             if arg.starts_with('-') {
    //                 eprintln!("Unkown argument {}", arg);
    //             } else if arg.trim().is_empty() {
    //               println!("oi")
    //             } else {
    //                 eprintln!("Unkown positional argument {}", arg);
    //             }
    //         },
    //     }
    // }

    // while let Some(arg) = args.next() {
    //     match &arg[..] {
    //         "-h" | "--help" => print_help(),
    //         "-v" | "--version" => println!("{:?}", env::var("CARGO_MANIFEST_DIR")),
    //         "-d" | "--directory" => {
    //             let directory_arg: String = args.next().expect("You must specify a directory");
    //             if directory_arg.chars().last().unwrap() == '/' {
    //                 params.change_directory_value(String::from(directory_arg));
    //             } else {
    //                 panic!("The directory does not exists, did you forget to add a trailing slash at the end?.");
    //             }
    //         },
    //         "-n" | "--name" => {
    //             let name_arg: String = args.next().expect("You must specify a name type");
    //             if name_arg == "random" {
    //                 params.change_name_value(String::from(name_arg));
    //             } else if name_arg == "numbers" {
    //                 params.change_name_value(String::from(name_arg));
    //             } else {
    //                 panic!("The specified name type does not exists");
    //             }
    //         },
    //         _ => {
    //             if arg.starts_with('-') {
    //                 eprintln!("Unkown argument {}", arg);
    //             } else {
    //                 eprintln!("Unkown positional argument {}", arg);
    //             }
    //         },
    //     }
    // }
    // return params;
}

fn print_help() {
    println!("{:?} {:?}", env::var("CARGO_MANIFEST_DIR"), env::var("CARGO_MANIFEST_DIR"));
    println!("{:?}", env::var("CARGO_PKG_DESCRIPTION"));

    println!(
    "
    USAGE:
        GNR [OPTION] [DIRECTORY]
        
    FLAGS:
        -h, --help       Prints this message
        -v, --version    Prints version information
        
    OPTIONS:
        -d, --directory <DIRECTORY>    Set the directory to rename the files in it
    "
    );
}

// Old code just for reference

// let mut params = Parameters { directory: "".to_string(), name: Some("".to_string()) };

// "-d" | "--directory" => {
//     if let Some(arg_directory) = args.next() {
//         Directory => arg_directory;
//     } else {
//         panic!("No directory specified.");
//     }
// },

// #![allow(dead_code)]
// use std::env;

// const VERSION: &str = env!("CARGO_PKG_VERSION");
// const NAME: &str = env!("CARGO_PKG_NAME");
// const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");

// #[derive(Debug)]
// struct Parameters {
//     directory: String,
//     name: Option<String>,
// }

// pub fn main_cli() {
//     let mut args = env::args().skip(1);
//     let mut params = Parameters { directory: "".to_string(), name: Some("".to_string()) };

//     while let Some(arg) = args.next() {
//         match &arg[..] {
//             "-h" | "--help" => print_help(),
//             "-v" | "--version" => println!("{}", VERSION),
//             "-d" | "--directory" => {
//                 let directory_arg: String = args.next().expect("You must specify a directory");
//                 if directory_arg.chars().last().unwrap() == '/' {
//                     params.change_parameters_values(directory_arg);
//                 } else {
//                     panic!("The directory does not exists, did you forget to add a trailing slash at the end?.");
//                 }
//             },
//             "-n" | "--name" => {
//                 let name_arg: String = args.next().expect("You must specify a name type");
//                 if name_arg == "random" {
                    
//                 } else if name_arg == "numbers" {
                    
//                 } else {
//                     panic!("The specified name type does not exists");
//                 }
//             },
//             _ => {
//                 if arg.starts_with('-') {
//                     println!("Unkown argument {}", arg);
//                 } else {
//                     println!("Unkown positional argument {}", arg);
//                 }
//             },
//         }
//     }
//     println!("{:?}", params)
// }

// impl Parameters {
//     fn change_parameters_values(&mut self, value: String) {
//         self.name = Some(String::from(value));
//         // self.name += 2;
//         // println!("{:?}", value)
//     }
// }

// pub fn print_help() {
//     println!("{NAME} {VERSION}");
//     println!("{DESCRIPTION}");

//     println!(
//     "
//     USAGE:
//         GNR [OPTION] [DIRECTORY]
        
//     FLAGS:
//         -h, --help       Prints this message
//         -v, --version    Prints version information
        
//     OPTIONS:
//         -d, --directory <DIRECTORY>    Set the directory to rename the files in it
//     "
//     );
// }

// // Old code just for reference
// // "-d" | "--directory" => {
// //     if let Some(arg_directory) = args.next() {
// //         Directory => arg_directory;
// //     } else {
// //         panic!("No directory specified.");
// //     }
// // },