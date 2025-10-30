use std::fs::File;
use std::io::{self, BufReader, Read, stdin};

use crate::wanted_data::WantedData;

#[derive(Default, Debug)]
pub struct Counter {
    use_stdin: bool,
    wanted: WantedData,
    bytes: usize,
    lines: usize,
    words: usize,
    chars: Option<usize>,
}

impl Counter {
    pub fn new(use_stdin: bool, wanted: WantedData) -> Self {
        Counter {
            use_stdin,
            wanted,
            ..Default::default()
        }
    }

    pub fn count(mut self, file: Option<String>) -> io::Result<Counter> {
        if self.use_stdin {
            let stdin = stdin();
            let lock = stdin.lock();
            self.count_selected_from_reader(lock, self.wanted)?;
        } else {
            let path = file.as_ref().expect("path missing");
            let file = File::open(path).expect("failed to open file");
            if self.wanted.bytes && !self.wanted.lines && !self.wanted.words && !self.wanted.chars {
                self.bytes = self.count_bytes_only(&file)?;
            } else {
                self.count_selected_from_reader(file, self.wanted)?;
            }
        }
        Ok(self)
    }

    pub fn display_counter(self) -> DisplayableCounter {
        DisplayableCounter {
            bytes: self.bytes,
            lines: self.lines,
            words: self.words,
            chars: self.chars,
        }
    }

    fn count_bytes_only(&self, file: &File) -> io::Result<usize> {
        if let Ok(md) = file.metadata() {
            if md.is_file() {
                return Ok(md.len() as usize);
            }
        }
        let mut r = BufReader::new(file);
        let mut buf = [0u8; 8192];
        let mut total = 0usize;
        loop {
            let n = r.read(&mut buf)?;
            if n == 0 {
                break;
            }
            total += n;
        }
        Ok(total)
    }

    fn count_selected_from_reader<R: Read>(
        &mut self,
        reader: R,
        wanted: WantedData,
    ) -> io::Result<()> {
        let mut reader = BufReader::new(reader);
        let mut buf = [0u8; 8192];

        let mut utf8_ok = true;
        let mut tail: Vec<u8> = Vec::new();

        let mut prev_was_ws_utf8 = true;
        let mut in_word_ascii = false;

        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            let chunk = &buf[..n];

            if wanted.bytes {
                self.bytes += n;
            }
            if wanted.lines {
                self.lines += chunk.iter().filter(|&&b| b == b'\n').count();
            }

            if !wanted.words && !wanted.chars {
                continue;
            }

            if !utf8_ok {
                if wanted.words {
                    for &b in chunk {
                        let is_ws = matches!(b, b' ' | b'\n' | b'\r' | b'\t' | 0x0C | 0x0B);
                        if is_ws {
                            in_word_ascii = false;
                        } else if !in_word_ascii {
                            in_word_ascii = true;
                            self.words += 1;
                        }
                    }
                }
                continue;
            }

            tail.extend_from_slice(chunk);

            loop {
                match std::str::from_utf8(&tail) {
                    Ok(s) => {
                        if wanted.chars {
                            self.chars.get_or_insert(0);
                            if let Some(ref mut cc) = self.chars {
                                *cc += s.chars().count();
                            }
                        }
                        if wanted.words {
                            for ch in s.chars() {
                                let is_ws = ch.is_whitespace();
                                if !is_ws && prev_was_ws_utf8 {
                                    self.words += 1;
                                }
                                prev_was_ws_utf8 = is_ws;
                            }
                        }
                        tail.clear();
                        break;
                    }
                    Err(e) => {
                        let up = e.valid_up_to();
                        if up > 0 {
                            let valid_slice = &tail[..up];
                            if let Ok(s) = std::str::from_utf8(valid_slice) {
                                if wanted.chars {
                                    self.chars.get_or_insert(0);
                                    if let Some(ref mut cc) = self.chars {
                                        *cc += s.chars().count();
                                    }
                                }
                                if wanted.words {
                                    for ch in s.chars() {
                                        let is_ws = ch.is_whitespace();
                                        if !is_ws && prev_was_ws_utf8 {
                                            self.words += 1;
                                        }
                                        prev_was_ws_utf8 = is_ws;
                                    }
                                }
                            }
                            tail.drain(..up);
                            if e.error_len().is_some() {
                                utf8_ok = false;
                                self.chars = None;

                                if wanted.words {
                                    for &b in &tail {
                                        let is_ws =
                                            matches!(b, b' ' | b'\n' | b'\r' | b'\t' | 0x0C | 0x0B);
                                        if is_ws {
                                            in_word_ascii = false;
                                        } else if !in_word_ascii {
                                            in_word_ascii = true;
                                            self.words += 1;
                                        }
                                    }
                                }
                                tail.clear();
                                break;
                            } else {
                                break;
                            }
                        } else {
                            if e.error_len().is_some() {
                                utf8_ok = false;
                                self.chars = None;

                                if wanted.words {
                                    for &b in &tail {
                                        let is_ws =
                                            matches!(b, b' ' | b'\n' | b'\r' | b'\t' | 0x0C | 0x0B);
                                        if is_ws {
                                            in_word_ascii = false;
                                        } else if !in_word_ascii {
                                            in_word_ascii = true;
                                            self.words += 1;
                                        }
                                    }
                                }
                                tail.clear();
                            }
                            break;
                        }
                    }
                }
            }
        }

        Ok(())
    }
}

pub struct DisplayableCounter {
    pub bytes: usize,
    pub lines: usize,
    pub words: usize,
    pub chars: Option<usize>,
}
