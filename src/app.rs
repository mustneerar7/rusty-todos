use std::io::{self, Write};

use crate::command::{Command, Filter};
use crate::db::Db;
use crate::error::AppError;

enum Flow {
    Continue,
    Quit,
}

pub fn run(db: &Db) -> Result<(), AppError> {
    println!("Todos. Type 'help' for commands, 'quit' to exit.");

    let mut input = String::new();

    loop {
        print!("> ");
        io::stdout().flush()?; // print! doesn't flush on its own

        input.clear();
        if io::stdin().read_line(&mut input)? == 0 {
            // 0 bytes read means end of input (Ctrl+D)
            println!();
            break;
        }

        let line = input.trim();
        if line.is_empty() {
            continue;
        }

        let command = match line.parse::<Command>() {
            Ok(command) => command,
            Err(e) => {
                eprintln!("error: {e}");
                continue;
            }
        };

        match execute(db, command) {
            Ok(Flow::Continue) => {}
            Ok(Flow::Quit) => break,
            Err(e) => eprintln!("error: {e}"),
        }
    }

    println!("Bye!");
    Ok(())
}

fn execute(db: &Db, command: Command) -> Result<Flow, AppError> {
    match command {
        Command::Add(title) => {
            let task = db.add(&title)?;
            println!("Added #{}.", task.id);
        }
        Command::List(filter) => print_tasks(db, filter)?,
        Command::Done(id) => {
            db.set_done(id, true)?;
            println!("Completed #{id}.");
        }
        Command::Undo(id) => {
            db.set_done(id, false)?;
            println!("Marked #{id} as pending.");
        }
        Command::Edit(id, title) => {
            db.rename(id, &title)?;
            println!("Renamed #{id}.");
        }
        Command::Delete(id) => {
            db.delete(id)?;
            println!("Deleted #{id}.");
        }
        Command::Clear => {
            let removed = db.clear_done()?;
            println!("Removed {removed} completed task(s).");
        }
        Command::Help => print_help(),
        Command::Quit => return Ok(Flow::Quit),
    }
    Ok(Flow::Continue)
}

fn print_tasks(db: &Db, filter: Filter) -> Result<(), AppError> {
    let tasks = db.list(filter)?;

    if tasks.is_empty() {
        println!("No tasks.");
        return Ok(());
    }

    for task in &tasks {
        println!("{task}");
    }

    let done = tasks.iter().filter(|t| t.done).count();
    println!("-- {done}/{} done", tasks.len());
    Ok(())
}

fn print_help() {
    println!(
        "\
Commands:
  add <title>          add a task            (alias: a)
  list [pending|done]  show tasks            (alias: ls)
  done <id>            mark a task done      (alias: d)
  undo <id>            mark a task pending   (alias: u)
  edit <id> <title>    rename a task         (alias: e)
  delete <id>          delete a task         (alias: rm, del)
  clear                delete all done tasks
  help                 show this help        (alias: h, ?)
  quit                 exit                  (alias: q, exit)"
    );
}
