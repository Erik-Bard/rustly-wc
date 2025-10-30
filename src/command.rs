use clap::{ArgAction, Parser};

#[derive(Parser, Debug)]
#[command(version, about, long_about=None)]
pub struct Command {
    pub file: Option<String>,

    #[arg(short='c', long="bytes", action=ArgAction::SetTrue)]
    pub bytes: bool,

    #[arg(short='l', long="lines", action=ArgAction::SetTrue)]
    pub lines: bool,

    #[arg(short='w', long="words", action=ArgAction::SetTrue)]
    pub words: bool,

    #[arg(short='m', long="chars", action=ArgAction::SetTrue)]
    pub chars: bool,
}