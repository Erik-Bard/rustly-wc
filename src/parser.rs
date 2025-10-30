use std::io;

use crate::{announcer::Announcer, command::Command, counter::{Counter, DisplayableCounter}, wanted_data::WantedData};

pub struct Parser<S: State> {
    pub state: S,
    file: Option<String>,
}

impl Parser<RawParser> {
    /// Constructs the entrypoint parser with arguments from Clap.
    pub fn new(args: Command) -> Parser<RawParser> {
        let wanted_data = WantedData::parse_flags(&args);
        let use_stdin = args.file.as_deref().map(|s| s == "-").unwrap_or(true);
        Parser::<RawParser> {
            state: RawParser {
                wanted_data,
                using_stdin: use_stdin,
            },
            file: args.file
        }
    }

    /// Counts the given values based on the previously set command arguments.
    pub fn count(self) -> io::Result<Parser<CountedParser>> {
        let counter = Counter::new(
            self.state.using_stdin,
            self.state.wanted_data
        ).count(self.file.clone())?;
        Ok(Parser::<CountedParser> {
            state: CountedParser {
                data: counter.display_counter()
            },
            file: self.file
        })
    }
}

impl Parser<CountedParser> {
    /// Creates the displayable data from the counted values.
    pub fn compute_display(self) -> Parser<AnnounceParser> {
        let mut announcer = Announcer::new();
        announcer.prepare_announcement(self.state.data);
        Parser::<AnnounceParser> {
            state: AnnounceParser {
                announcer
            },
            file: self.file
        }
    }
}

impl Parser<AnnounceParser> {
    /// Prints the parsed values back to user as per specification.
    pub fn announce(self) -> () {
        self.state.announcer.announce(self.file.as_deref());
    }
}

pub trait State {}

pub struct RawParser {
    pub wanted_data: WantedData,
    pub using_stdin: bool,
}

pub struct CountedParser {
    pub data: DisplayableCounter
}

pub struct AnnounceParser {
    pub announcer: Announcer
}

impl State for RawParser {}
impl State for CountedParser {}
impl State for AnnounceParser {}
