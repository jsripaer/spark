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
    /// action can be `idea`, `plan` or `show`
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
    let spark_home = home_dir().unwrap_or_else(|| {
        eprintln!("Couldn't find your home directory, creating data directory");
        let local_data = current_dir().unwrap().join(DIR);
        if !exists(&local_data).unwrap_or(false) { create_dir(&local_data).unwrap(); };
        local_data
    }).join(DIR);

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
            show_ideas(idea_file);
            show_plans(plan_file);
        }
        _ => {
            eprintln!("Unknown action: {}. Use 'idea', 'plan', or 'show'.", args.action);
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
    write(file, data).ok();
    Ok(())
}

fn add_plan(file: &PathBuf, spark: Spark) -> Result<()> {
    let raw_data = load_json(&file);
    let mut data: Vec<Spark> = serde_json::from_str(&raw_data)?;
    data.push(spark);

    println!("You have recorded {} plans.", data.len());
    let data = serde_json::to_string_pretty(&data)?;
    write(file, data).ok();
    Ok(())
}

fn show_ideas(file: PathBuf) {
    let raw_data = load_json(&file);
    let data: Vec<Spark> = serde_json::from_str(&raw_data).unwrap_or_default();

    if data.is_empty() {
        println!("No ideas recorded yet.");
        return;
    }

    println!("\n=== Ideas ({}) ===", data.len());
    for spark in &data {
        let time_str = spark.time.duration_since(std::time::SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        println!("[{}] {}", time_str, spark.content);
    }
}

fn show_plans(file: PathBuf) {
    let raw_data = load_json(&file);
    let data: Vec<Spark> = serde_json::from_str(&raw_data).unwrap_or_default();

    if data.is_empty() {
        println!("No plans recorded yet.");
        return;
    }

    println!("\n=== Plans ({}) ===", data.len());
    for spark in &data {
        let time_str = spark.time.duration_since(std::time::SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        println!("[{}] {}", time_str, spark.content);
    }
}
