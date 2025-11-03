use std::collections::{HashMap};
use std::ffi::{ OsString};
use std::{env, fs, vec};

enum Mode {
    COPY,
    MOVE
}

fn move_fiel(path: &OsString, target: &OsString) {
}

fn main() {
    let args = env::args().nth(1);

    let mut mode = Mode::MOVE; 

    if let Some(arg) = args {
        if arg == "--copy" || arg == "-c" {
           mode = Mode::COPY; 
        } else {
            panic!("Invalid options");
        }
    }

    let working_dir = env::current_dir().expect("Failed to get working directory");

    let mut all_files: HashMap<OsString, Vec<OsString>> = HashMap::new();

    fs::read_dir(&working_dir).unwrap().for_each(|d| {
        if let Ok(x) = d {
            if let Some(p) =  x.path().extension() {
                if let Some(key ) = all_files.get_mut(&p.to_os_string()) {
                    key.push(x.file_name());
                } else {
                    all_files.insert(p.to_os_string(), vec![x.file_name()]);
                }
            }
        }
    });

    for ext in all_files {
        if let Ok(sub_dir_exist) = fs::exists(&ext.0) {
            if sub_dir_exist == true {
                let data = ext.1;
                for i in data {
                    println!("{}", i.to_string_lossy());
                }
            } else {
                match fs::create_dir(&ext.0) {
            Ok(_) => {
                let data = ext.1;
                for i in data {
                    println!("{}", i.to_string_lossy());
                }

            },
            Err(_) => {
                let e = &ext.0;
                println!("Failed to create subdirectory for {}", e.to_string_lossy())
            }
        }
            }
        }

    }


    println!("Hello, world!");
}
