use std::{env, fs::{self, OpenOptions}, io::{Read, Write}, process::exit};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(about)]
struct Args {
    #[command(subcommand)]
    command: Commands
}

#[derive(Subcommand)]
enum Commands {
    /// Removes a task (0 indexed)
    Rem {
        /// Index for removal
        index: Option<i16>,
        /// Assume yes on deletion
        #[arg(long, short)]
        yes: bool
    },
    /// Removes the last task
    Pop {
        #[arg(long, short)]
        yes: bool
    },
    /// Adds a task
    Add {
        task: String
    },
    /// Shows tasks
    Show {
        #[arg(short, long)]
        enumerate: Option<bool>
    },
}

fn default_todo_path() -> String {

    match env::home_dir() {
        Some(val) => {
            let mut s = val.into_os_string().into_string().unwrap_or("".to_string());
            s.push_str("/.todo");
            s
        }
        None => panic!("Failed to get $HOME")
    }
}

fn file_read() -> String {
    return fs::read_to_string(default_todo_path())
        .unwrap_or(String::from(""))
}

fn file_as_arr() -> Box<Vec<String>> {
    let mut members: Box<Vec<String>> = Box::new(Vec::<String>::new());

    for line in file_read().lines() {
        members.push(String::from(line))
    }

    return members;
}

fn vec_to_string(bytes: Vec<u8>) -> String {
    let s = match str::from_utf8(&bytes) {
        Ok(v) => String::from(v),
        Err(e) => panic!("Invalid UTF-8 sequence: {}", e),
    };

    return s
}

fn rem_task(task_idx: i16, yes: bool) {
    let mut file_arr = file_as_arr();
    let true_idx: usize = if task_idx < 0 { file_arr.len() - 1 } else { task_idx as usize };

    if true_idx > file_arr.len() {
        panic!("Index {} invalid for task count {}", true_idx, file_arr.len())
    }

    if !yes {
        print!("\nDelete task '{}'? [y/N] ", file_arr[true_idx]);
        _ = std::io::stdout().flush();

        let input = std::io::stdin()
            .bytes() 
            .next()
            .and_then(|result| result.ok());

        if input.unwrap() != 'y' as u8 {
            println!("Aborting...");
            exit(0);
        }
    }
    
    file_arr.remove(true_idx);

    let mut file = OpenOptions::new()
        .write(true)
        .append(false)
        .create(true)
        .open(default_todo_path())
        .unwrap();

    let true_content = file_arr.join("\n");
    
    if let Err(e) = file.write(true_content.as_bytes()) {
        panic!("Failed to write tasks after deletion!\n -> {e}")
    }
}

fn add_task(task_val: String) {
    let mut file = OpenOptions::new()
        .write(true)
        .append(true)
        .create(true)
        .open(default_todo_path())
        .unwrap();

    
    if let Err(e) = file.write(task_val.as_bytes()) {
        panic!("Failed to append task!\n -> {e}")
    }
}

fn show_tasks(enumerate: bool) {
    let file_content: String = match fs::read(default_todo_path()) {
        Ok(v) =>
            vec_to_string(v),
        Err(e) =>
            panic!("Failed to read .todo ({e} ({}))", default_todo_path()),
    };

    file_content
        .trim()
        .lines()
        .enumerate()
        .for_each(
            |v| {
                if enumerate {
                    println!("{}: {}", v.0, v.1);
                } else {
                    println!("{}", v.1);
                }
            });
}

fn main() {
    let args = Args::parse();

    match args.command {
        Commands::Rem { index, yes } =>
            rem_task(
                index.unwrap_or(0),
                yes),
        Commands::Add { task } => 
            add_task(
                task),
        Commands::Show { enumerate } => 
            show_tasks(
                enumerate.unwrap_or(false)),
        Commands::Pop { yes } =>
            rem_task(
                -1,
                yes),
    }
}
