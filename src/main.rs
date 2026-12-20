use gref::{app, cli, model, search};
use std::process::ExitCode;

fn main() -> ExitCode {
    match run(cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: cli::CliArgs) -> Result<(), String> {
    let pattern = search::compile_search_pattern(&args.pattern, args.ignore_case, args.regex)
        .map_err(|e| format!("Error compiling search pattern: {e}"))?;
    let results = search::perform_search_adaptive(
        &args.root_path,
        &pattern,
        &args.exclude,
        search::default_skip_hidden(&args.root_path, args.hidden),
        !args.no_ignore,
    )
    .map_err(|e| format!("Error during search: {e}"))?;

    if results.is_empty() {
        println!("No results found for the pattern: {}", args.pattern);
        return Ok(());
    }

    let mode = if args.replacement.is_some() {
        model::AppMode::Default
    } else {
        model::AppMode::SearchOnly
    };
    let mut m = model::Model::new(
        results,
        args.pattern,
        args.replacement.unwrap_or_default(),
        pattern,
        mode,
        args.regex,
    );
    app::run(&mut m).map_err(|e| format!("Error running the program: {e}"))
}
