use std::{fmt, io::Write};

use log::SetLoggerError;

pub mod color {
    use std::fmt;

    const RED: &str = "\x1b[31m";
    const YELLOW: &str = "\x1b[33m";
    const GREEN: &str = "\x1b[32m";
    const BLUE: &str = "\x1b[34m";
    const GRAY: &str = "\x1b[37m";
    const RESET: &str = "\x1b[0m";

    pub struct Red<'a, T: ?Sized>(&'a T);
    pub struct Yellow<'a, T: ?Sized>(&'a T);
    pub struct Gray<'a, T: ?Sized>(&'a T);
    pub struct Blue<'a, T: ?Sized>(&'a T);
    pub struct Green<'a, T: ?Sized>(&'a T);

    impl<T: fmt::Display> fmt::Display for Green<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}{}{}", GREEN, self.0, RESET)
        }
    }

    impl<T: fmt::Debug> fmt::Debug for Green<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            if f.alternate() {
                write!(f, "{}{:#?}{}", GREEN, self.0, RESET)
            } else {
                write!(f, "{}{:?}{}", GREEN, self.0, RESET)
            }
        }
    }

    impl<T: fmt::Display> fmt::Display for Red<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}{}{}", RED, self.0, RESET)
        }
    }

    impl<'a, T: fmt::Debug> fmt::Debug for Red<'a, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            if f.alternate() {
                write!(f, "{}{:#?}{}", RED, self.0, RESET)
            } else {
                write!(f, "{}{:?}{}", RED, self.0, RESET)
            }
        }
    }

    impl<T: fmt::Display> fmt::Display for Yellow<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}{}{}", YELLOW, self.0, RESET)
        }
    }

    impl<T: fmt::Debug> fmt::Debug for Yellow<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            if f.alternate() {
                write!(f, "{}{:#?}{}", YELLOW, self.0, RESET)
            } else {
                write!(f, "{}{:?}{}", YELLOW, self.0, RESET)
            }
        }
    }

    impl<T: fmt::Display> fmt::Display for Gray<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}{}{}", GRAY, self.0, RESET)
        }
    }

    impl<T: fmt::Debug> fmt::Debug for Gray<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            if f.alternate() {
                write!(f, "{}{:#?}{}", GRAY, self.0, RESET)
            } else {
                write!(f, "{}{:?}{}", GRAY, self.0, RESET)
            }
        }
    }

    impl<T: fmt::Display> fmt::Display for Blue<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}{}{}", BLUE, self.0, RESET)
        }
    }

    impl<T: fmt::Debug> fmt::Debug for Blue<'_, T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            if f.alternate() {
                write!(f, "{}{:#?}{}", BLUE, self.0, RESET)
            } else {
                write!(f, "{}{:?}{}", BLUE, self.0, RESET)
            }
        }
    }

    pub fn red<T: ?Sized>(value: &T) -> Red<'_, T> {
        Red(value)
    }

    pub fn yellow<T: ?Sized>(value: &T) -> Yellow<'_, T> {
        Yellow(value)
    }

    pub fn gray<T: ?Sized>(value: &T) -> Gray<'_, T> {
        Gray(value)
    }

    pub fn blue<T: ?Sized>(value: &T) -> Blue<'_, T> {
        Blue(value)
    }

    pub fn green<T: ?Sized>(value: &T) -> Green<'_, T> {
        Green(value)
    }
}

pub struct Logger {
    level: log::Level,
    stdout_is_tty: bool,
    stderr_is_tty: bool,
}

impl Logger {
    pub fn new(level: log::Level) -> Self {
        Self {
            level,
            stdout_is_tty: atty::is(atty::Stream::Stdout),
            stderr_is_tty: atty::is(atty::Stream::Stderr),
        }
    }
}

pub fn init_with_level(level: log::Level) -> Result<(), SetLoggerError> {
    let logger = Logger::new(level);
    let logger = Box::leak(Box::new(logger));
    log::set_logger(logger).map(|()| log::set_max_level(level.to_level_filter()))
}

impl log::Log for Logger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= self.level
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            match record.level() {
                log::Level::Error | log::Level::Warn => {
                    let mut stderr = std::io::stderr();
                    log_record(record, &mut stderr, self.stderr_is_tty);
                }
                _ => {
                    let mut stdout = std::io::stdout();
                    log_record(record, &mut stdout, self.stdout_is_tty);
                }
            }
        }
    }

    fn flush(&self) {}
}

fn log_record<S: Write>(record: &log::Record, stream: &mut S, is_tty: bool) {
    match record.level() {
        log::Level::Error => log_args(&format_args!("[{}] ", color::red(&"ERR")), stream, is_tty),
        log::Level::Warn => log_args(
            &format_args!("[{}] ", color::yellow(&"WRN")),
            stream,
            is_tty,
        ),
        _ => {}
    }

    log_args(&format_args!("{}\n", record.args()), stream, is_tty);
}

fn log_args<S: Write>(args: &fmt::Arguments, stream: &mut S, is_tty: bool) {
    if is_tty {
        write!(stream, "{}", args).unwrap();
    } else {
        let with_ansi = format!("{}", args);
        let cleaned = ansi_escape_sequences::strip_ansi(&with_ansi);
        write!(stream, "{}", cleaned).unwrap();
    }
}
