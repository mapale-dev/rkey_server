use tracing_subscriber::EnvFilter;

use tracing_subscriber::fmt::{
    format::{FormatEvent, FormatFields, Writer},
    FmtContext,
};

struct SingleLine;

impl<S, N> FormatEvent<S, N> for SingleLine
where
    S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        ctx: &FmtContext<'_, S, N>,
        mut w: Writer<'_>,
        event: &tracing::Event<'_>,
    ) -> std::fmt::Result {
        // [15:54:27.246][INFO] <event fields...>
        let ts = chrono::Local::now().format("%H:%M:%S%.3f");

        write!(&mut w, "[{}][", ts)?;

        let level = *event.metadata().level();
        let level_str = level.as_str();

        if w.has_ansi_escapes() {
            use nu_ansi_term::Color;
            let painted = match level {
                tracing::Level::ERROR => Color::Red.bold().paint(level_str),
                tracing::Level::WARN => Color::Yellow.bold().paint(level_str),
                tracing::Level::INFO => Color::Green.bold().paint(level_str),
                tracing::Level::DEBUG => Color::Blue.bold().paint(level_str),
                tracing::Level::TRACE => Color::Purple.bold().paint(level_str),
            };
            write!(&mut w, "{}", painted)?;
        } else {
            write!(&mut w, "{}", level_str)?;
        }

        write!(&mut w, "]")?;

        ctx.field_format().format_fields(w.by_ref(), event)?;
        writeln!(&mut w)
    }
}

pub fn init() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        EnvFilter::new("info,tower_http=info,axum=info,hyper=warn,reqwest=warn")
    });

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(true)
        .event_format(SingleLine)
        .init();
}
