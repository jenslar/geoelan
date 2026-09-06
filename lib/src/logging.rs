use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::format;

pub fn init_log_subscriber(max_level: LevelFilter) {
    // let time_format = time::format_description::parse(
    //     "[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:3]"
    // ).unwrap();
    // let time_offset = time::UtcOffset::current_local_offset()
    //     .unwrap_or_else(|_| time::UtcOffset::UTC);
    // let timer = fmt::time::OffsetTime::new(time_offset, time_format);
    tracing_subscriber::fmt()
        .with_max_level(max_level)
        .with_file(false)
        .with_line_number(false)
        .with_level(false)
        // .event_format(format().with_source_location(false))
        .without_time()
        // .with_timer(timer)
        .init();
}

/// Outputs nothing but the message passed to e.g. `info!()`.
/// nothing else. Good for emulating println for the CLI version.
pub fn init_log_subscriber_clean(max_level: LevelFilter) {
    tracing_subscriber::fmt()
        .with_max_level(max_level)
        .event_format(
            format()
                .without_time()
                .with_level(false)
                .with_target(false)
                .with_thread_ids(false)
                .with_thread_names(false)
                .with_file(false)
                .with_line_number(false)
                .with_ansi(false),
        )
        .init();
}

/// Initialises log subcriber
/// with max level `INFO`.
pub fn init_logging_info() {
    init_log_subscriber(LevelFilter::INFO);
}

/// Initialises log subcriber
/// with max level `INFO` and only
/// outputs the message passed to e.g. info!(),
/// nothing else.
/// Practical to get standard println output
/// for the CLI version.
pub fn init_logging_info_clean() {
    init_log_subscriber_clean(LevelFilter::INFO);
}

/// Initialises log subcriber
/// with max level `WARN`.
pub fn init_logging_warn() {
    init_log_subscriber(LevelFilter::WARN);
}

/// Initialises log subcriber
/// with max level `ERROR`.
pub fn init_logging_error() {
    init_log_subscriber(LevelFilter::ERROR);
}

/// Initialises log subcriber
/// with max level `DEBUG`.
pub fn init_logging_debug() {
    init_log_subscriber(LevelFilter::DEBUG);
}
