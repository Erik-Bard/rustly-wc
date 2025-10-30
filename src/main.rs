use std::io;
use clap::Parser;
use rustly_wc::command::Command;

fn main() -> io::Result<()> {
    let args = Command::parse();
    
    let p2 = rustly_wc::parser::Parser::new(args);
    let p3 = p2.count()?;
    let p4 = p3.compute_display();
    p4.announce();

    Ok(())
}