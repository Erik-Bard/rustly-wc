use crate::command::Command;

#[derive(Clone, Copy, Default, Debug)]
pub struct WantedData {
    pub bytes: bool,
    pub lines: bool,
    pub words: bool,
    pub chars: bool,
    pub use_flags: bool,
}

impl WantedData {
    pub fn parse_flags(args: &Command) -> Self {
        let no_flags = !args.bytes && !args.lines && !args.words && !args.chars;
        let wanted = if no_flags {
            WantedData {
                bytes: true,
                lines: true,
                words: true,
                chars: false,
                use_flags: no_flags
            }
        } else {
            WantedData {
                bytes: args.bytes,
                lines: args.lines,
                words: args.words,
                chars: args.chars,
                use_flags: no_flags
            }
        };
        wanted
    }
}