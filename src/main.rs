use std::env;
use std::process::{Command, Stdio, exit};
use std::time::{Duration, Instant};
use std::thread;

fn main() {
    // 1. Collect arguments
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage: {} <seconds> <command> [args...]", args[0]);
        exit(1);
    }

    // 2. Parse the timeout duration
    let timeout_secs: u64 = match args[1].parse() {
        Ok(s) => s,
        Err(_) => {
            eprintln!("Error: Invalid duration '{}'", args[1]);
            exit(1);
        }
    };

    let command_name = &args[2];
    let command_args = &args[3..];

    // 3. Spawn the child process
    let mut child = match Command::new(command_name)
        .args(command_args)
        .stdout(Stdio::inherit()) // Pipe stdout to parent
        .stderr(Stdio::inherit()) // Pipe stderr to parent
        .spawn() 
    {
        Ok(child) => child,
        Err(e) => {
            eprintln!("Failed to execute command '{}': {}", command_name, e);
            exit(1);
        }
    };

    let start_time = Instant::now();
    let timeout_duration = Duration::from_secs(timeout_secs);

    // 4. Monitor the process loop
    loop {
        // Check if the process has finished (non-blocking)
        match child.try_wait() {
            Ok(Some(status)) => {
                // Process finished naturally; pass along its exit code
                exit(status.code().unwrap_or(0));
            }
            Ok(None) => {
                // Process is still running. Check if we timed out.
                if start_time.elapsed() >= timeout_duration {
                    // Timeout reached: Kill the process
                    let _ = child.kill(); 
                    // Wait to clean up the zombie process resource
                    let _ = child.wait(); 
                    
                    eprintln!("Timed out after {} seconds", timeout_secs);
                    exit(124); // 124 is the standard exit code for GNU timeout
                }

                // Sleep briefly to prevent high CPU usage (polling)
                thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                eprintln!("Error waiting for process: {}", e);
                exit(1);
            }
        }
    }
}