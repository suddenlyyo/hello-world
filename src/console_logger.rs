use std::io::{stderr, stdout};
use log::{Record, Level, Metadata, LevelFilter, SetLoggerError};
use env_logger::{Builder, Target};

static CONSOLE_LOGGER: ConsoleLogger = ConsoleLogger;

struct ConsoleLogger;

impl log::Log for ConsoleLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= Level::Info
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            println!("Rust says: {} - {}", record.level(), record.args());
        }
    }

    fn flush(&self) {}
}

fn replace_err() {
    //记录信息时，用标准输出 stdout 替换标准错误 stderr
    //使用 Builder::target 创建自定义的日志记录器配置，将日志输出的目标设置为 Target::Stdout
    Builder::new()
        .target(Target::Stdout)
        .init();
}
#[test]
fn replace_err_test() {
    //记录信息时，用标准输出 stdout 替换标准错误 stderr
    //使用 Builder::target 创建自定义的日志记录器配置，将日志输出的目标设置为 Target::Stdout
    Builder::new()
        .target(Target::Stdout)
        .init();

    log::error!("This error has been printed to Stdout");
}
///实现一个打印到stdout的自定义记录器 ConsoleLogger.<br>
///为了使用日志宏,ConsoleLogger实现了log::Log trait,通过log::set_logger安置.<br>
///日志等级从高到低：error!!>info>debug!>trance!
pub fn custom_log(level:LevelFilter){
    log::set_logger(&CONSOLE_LOGGER).unwrap();
    log::set_max_level(level);
}
#[test]
fn println_log() {
//实现一个打印到 stdout 的自定义记录器 ConsoleLogger。
// 为了使用日志宏，ConsoleLogger 实现了 log::Log trait，通过 log::set_logger 安置
    log::set_logger(&CONSOLE_LOGGER).unwrap();
    log::set_max_level(LevelFilter::Info);

    log::info!("hello log");
    log::warn!("warning");
    log::error!("oops");
}