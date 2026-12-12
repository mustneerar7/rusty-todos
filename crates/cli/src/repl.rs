//! The interactive loop: read a line, parse it, run it, print the result.

use std::io::{self, Write};

use todos_core::{Db, Result, Task};

use crate::command::Command;

/// What the loop should do after a command runs.
enum Flow {
  Continue,
  Quit,
}

/// Only fails if stdin/stdout break. Bad input and failed commands are
/// printed, and the loop carries on.
pub fn run(db: &Db) -> io::Result<()> {
  println!("Todos. Type 'help' for commands, 'quit' to exit.");

  // One buffer, reused for every line.
  let mut input = String::new();

  loop {
    print!("> ");
    io::stdout().flush()?; // print! doesn't flush on its own

    input.clear();
    if io::stdin().read_line(&mut input)? == 0 {
      println!(); // end of input (Ctrl+D)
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

fn execute(db: &Db, command: Command) -> Result<Flow> {
  match command {
    Command::Add(title) => {
      let task = db.add(&title)?;
      println!("Added #{}.", task.id);
    }
    Command::List(filter) => print_tasks(&db.list(filter)?),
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

fn print_tasks(tasks: &[Task]) {
  if tasks.is_empty() {
    println!("No tasks.");
    return;
  }

  for task in tasks {
    let mark = if task.done { "x" } else { " " };
    println!("[{mark}] {:>3}  {}", task.id, task.title);
  }

  let done = tasks.iter().filter(|task| task.done).count();
  println!("-- {done}/{} done", tasks.len());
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
