use std::collections::HashMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::{env, fs, vec};

enum MODE {
    COPY,
    MOVE,
}

fn copy_file(path: &OsString, target: &PathBuf) {
    match fs::copy(path, target.join(path)) {
        Ok(_) => {
            println!("{}", target.join(path).to_string_lossy())
        }
        Err(_) => {
            println!("Failed -> {}", target.join(path).to_string_lossy())
        }
    }
}

fn print_files(files: &Vec<OsString>) {
    println!("----------------");
    for file in files {
        println!("{}", file.to_string_lossy());
    }
}

fn main() {
    let args = env::args().nth(1);

    let mut mode = MODE::MOVE;

    if let Some(arg) = args {
        if arg == "--copy" || arg == "-c" {
            mode = MODE::COPY;
        } else {
            panic!("Invalid options");
        }
    }

    let working_dir = env::current_dir().expect("Failed to get working directory");

    let mut all_files: HashMap<OsString, Vec<OsString>> = HashMap::new();

    fs::read_dir(&working_dir).unwrap().for_each(|d| {
        if let Ok(x) = d {
            if let Some(p) = x.path().extension() {
                if let Some(key) = all_files.get_mut(&p.to_os_string()) {
                    key.push(x.file_name());
                } else {
                    all_files.insert(p.to_os_string(), vec![x.file_name()]);
                }
            }
        }
    });

    let mut new_path: PathBuf = PathBuf::from(working_dir);

    match mode {
        MODE::COPY => {
            new_path = new_path.join("organized-files");
        }
        _ => {}
    };

    println!("TARGET {}", new_path.to_string_lossy());

    for ext in all_files {
        let new_target = new_path.join(ext.0);
        if let Ok(sub_dir_exist) = fs::exists(&new_target) {
            if sub_dir_exist == true {
                for file in &ext.1 {
                    copy_file(file, &new_target);

                    match mode {
                        MODE::MOVE => match fs::remove_file(file) {
                            Ok(_) => {}
                            Err(_) => {}
                        },
                        _ => {}
                    };
                }
            } else {
                match fs::create_dir_all(&new_target) {
                    Ok(_) => {
                        for file in &ext.1 {
                            copy_file(file, &new_target);

                            match mode {
                                MODE::MOVE => match fs::remove_file(file) {
                                    Ok(_) => {}
                                    Err(_) => {}
                                },
                                _ => {}
                            };
                        }
                    }
                    Err(_) => println!(
                        "Failed to create subdirectory for {}",
                        new_target.to_string_lossy()
                    ),
                }
            }
        }
    }
}
