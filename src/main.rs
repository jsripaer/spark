use std::{env::home_dir};
use std::env::current_dir;
use std::fs::{create_dir, exists, read_to_string, write};
use std::path::PathBuf;
use clap::Parser;
use serde_json;
use serde_json::Result;

/// Record your ideas in command line.
/// This library stands for those who are busy with something while also have
/// unexpected ideas from time to time. A wise method to prevent losing them
/// is to write them down and then focus on the task easily. This software 
/// helps you to manage and organize them efficiently.

#[derive(Parser)]
struct Args {
    /// action can be `idea`, `plan`, `show` or `ok`
    action: String,
    /// title can be avoided, rather filled with time (optional for show)
    #[arg(default_value = "")]
    title: String,
    /// content is the specific idea (optional for show)
    #[arg(default_value = "")]
    content: String,
}

mod info;
use info::Spark;

const DIR: &str = ".spark_data";

fn main() {
    let spark_home = if let Some(home) = home_dir() {
        let path = home.join(DIR);
        if !exists(&path).unwrap_or(false) { create_dir(&path).unwrap(); };
        path
    } else {
        eprintln!("Couldn't find your home directory, creating data directory");
        let local_data = current_dir().unwrap().join(DIR);
        if !exists(&local_data).unwrap_or(false) { create_dir(&local_data).unwrap(); };
        local_data
    };

    let idea_file = spark_home.join("idea.json");
    let plan_file = spark_home.join("plan.json");

    let args = Args::parse();

    match args.action.as_str() {
        "idea" => {
            if args.content.is_empty() {
                eprintln!("Error: idea requires content");
                return;
            }
            let spark = Spark::new(args.title, args.content);
            if let Err(e) = add_idea(&idea_file, spark) {
                eprintln!("Error saving idea: {}", e);
            }
        }
        "plan" => {
            if args.content.is_empty() {
                eprintln!("Error: plan requires content");
                return;
            }
            let spark = Spark::new(args.title, args.content);
            if let Err(e) = add_plan(&plan_file, spark) {
                eprintln!("Error saving plan: {}", e);
            }
        }
        "show" => {
            if args.title.is_empty() {
                show_ideas(&idea_file);
                show_plans(&plan_file);
            } else {
                let found = show_by_title(&idea_file, args.title.as_str()) + 
                    show_by_title(&plan_file, args.title.as_str());
                if found == 0 {
                    println!("No items found with title '{}'.", args.title);
                }
            }
        }
        "ok" => {
            if args.title.is_empty() {
                eprintln!("Error: ok requires a title");
                return;
            }
            let removed = remove_by_title(&idea_file, &args.title) + remove_by_title(&plan_file, &args.title);
            if removed > 0 {
                println!("Removed {} item(s) with title '{}'.", removed, args.title);
            } else {
                println!("No items found with title '{}'.", args.title);
            }
        }
        _ => {
            eprintln!("Unknown action: {}. Use 'idea', 'plan', 'show', or 'ok'.", args.action);
        }
    }
}

fn load_json(file: &PathBuf) -> String {
    if !exists(file).unwrap_or(false) {
        String::from("[]")
    } else {
        read_to_string(file).unwrap_or_else(|_| String::from("[]"))
    }
}

fn add_idea(file: &PathBuf, spark: Spark) -> Result<()> {
    let raw_data = load_json(&file);
    let mut data: Vec<Spark> = serde_json::from_str(&raw_data)?;
    data.push(spark);

    println!("You have recorded {} ideas.", data.len());
    let data = serde_json::to_string_pretty(&data)?;
    write(file, data).unwrap_or_else(|e| eprintln!("Error writing idea: {}", e));
    Ok(())
}

fn add_plan(file: &PathBuf, spark: Spark) -> Result<()> {
    let raw_data = load_json(&file);
    let mut data: Vec<Spark> = serde_json::from_str(&raw_data)?;
    data.push(spark);

    println!("You have recorded {} plans.", data.len());
    let data = serde_json::to_string_pretty(&data)?;
    write(file, data).unwrap_or_else(|e| eprintln!("Error writing plan: {}", e));
    Ok(())
}

fn show_ideas(file: &PathBuf) {
    let raw_data = load_json(file);
    let data: Vec<Spark> = serde_json::from_str(&raw_data).unwrap_or_default();

    if data.is_empty() {
        println!("No ideas recorded yet.");
        return;
    }

    println!("\n=== Ideas ({}) ===", data.len());
    for spark in &data {
        println!("[{}] {} - {}", spark.time, spark.title, spark.content);
    }
}

fn show_plans(file: &PathBuf) {
    let raw_data = load_json(file);
    let data: Vec<Spark> = serde_json::from_str(&raw_data).unwrap_or_default();

    if data.is_empty() {
        println!("No plans recorded yet.");
        return;
    }

    println!("\n=== Plans ({}) ===", data.len());
    for spark in &data {
        println!("[{}] {} - {}", spark.time, spark.title, spark.content);
    }
}

fn show_by_title(file: &PathBuf, title: &str) -> usize {
    let raw_data = load_json(file);
    let data: Vec<Spark> = serde_json::from_str(&raw_data).unwrap_or_default();

    let mut found = 0;
    for spark in &data {
        if spark.title == title {
            println!("[{}] {} - {}", spark.time, spark.title, spark.content);
            found += 1;
        }
    }

    found
}

fn remove_by_title(file: &PathBuf, title: &str) -> usize {
    let raw_data = load_json(file);
    let mut data: Vec<Spark> = serde_json::from_str(&raw_data).unwrap_or_default();
    let original_len = data.len();
    data.retain(|spark| spark.title != title);
    let removed = original_len - data.len();

    if removed > 0 {
        let json = serde_json::to_string_pretty(&data).unwrap();
        if write(file, json).is_err() {
            eprintln!("Error: failed to save after removing '{}'.", title);
            return 0;
        }
    }

    removed
}
