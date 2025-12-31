use super::shared_types::TerminalMessage;
use std::io::{prelude, stdin};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;

impl TerminalMessage {
    pub fn get_args(s: &str, num_args: usize) -> Option<Vec<&str>> {
        let split_spaces: Vec<&str> = s.split(" ").collect();
        if split_spaces.len() != num_args {
            return None;
        }
        Some(split_spaces)
    }
    pub fn new(message_str: &str) -> TerminalMessage {
        let to_match = String::from(message_str.trim());
        match to_match {
            x if x.starts_with("p") => {
                if let Some(x) = TerminalMessage::get_args(&x, 2) {
                    let key = x[0].into();
                    let value = x[1].into();
                    return TerminalMessage::Put(key, value);
                } else {
                    return TerminalMessage::Error("Incorrect Number of arguments to put".into());
                }
            }
            x if x.starts_with("g") => {
                if let Some(x) = TerminalMessage::get_args(&x, 1) {
                    let key = x[0].into();
                    return TerminalMessage::Get(key);
                } else {
                    return TerminalMessage::Error("Incorrect number of arguments to get".into());
                }
            }
            x if x.starts_with("x") => TerminalMessage::Close,
            _ => TerminalMessage::Error("No command found".into()),
        }
    }
}

pub struct Repl {
    channel_input: Sender<TerminalMessage>,
}

impl Repl {
    pub fn new<T>(channel_input: Sender<TerminalMessage>) -> thread::JoinHandle<()> {
        thread::spawn(move || {
            let repl = Repl {
                channel_input: channel_input,
            };
            repl.start();
        })
    }
    /**
     *
     * Blocks thread, reads input, sends messages through channel
     */
    fn start(&self) -> () {
        let mut inp = String::new();
        loop {
            let std_in = stdin();
            std_in
                .read_line(&mut inp)
                .expect("Error reading stdin, panic");
            let trimmed_inp = inp.trim();
            let msg = TerminalMessage::new(trimmed_inp);
            match msg {
                TerminalMessage::Error(msg) => println!("{}", msg),
                TerminalMessage::Close => {
                    println!("Goodbye");
                    break;
                }
                _ => self.channel_input.send(msg).unwrap(),
            };
        }
    }
}
