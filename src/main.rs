mod service;
mod cli;

struct ConsoleFlags {
    service: bool,
    cli: bool,
    about: bool,
    help: bool,
}

fn get_console_flags() -> ConsoleFlags {
    let args = std::env::args().skip(1).collect::<Vec<String>>();

    let mut service = false;
    let mut cli = false;
    let mut about = false;
    let mut help = false;

    for arg in args {
        match arg.as_ref() {
            "--service" | "-s" => service = true,
            "--cli" | "-c" => cli = true,
            "--about" | "-a" => about = true,
            "--help" | "-h" => help = true,
            _ => {
                eprintln!("Unknown argument: {}", arg);
                print_usage();
                std::process::exit(1);
            },
        }
    }

    ConsoleFlags {
        service,
        cli,
        about,
        help,
    }
}

fn print_usage() {
    eprintln!(r#"Usage:
    wanye-mcservman [args]

Arguments:
    --service, -s
    --cli, -c
    --about, -a
    --help, -h"#);
}

fn print_about() {
    println!("{}", include_str!("about.txt"))
}

#[tokio::main]
async fn main() {
    let mut flags = get_console_flags();
    let count = flags.service as i8 + flags.cli as i8 + flags.about as i8 + flags.help as i8;
    if count == 0 {
        flags.cli = true;
    } else if count > 1 {
        eprintln!("Multiple flags found.");
        print_usage();
        std::process::exit(1);
    }

    if flags.service {
        service::run_service();
    } else if flags.cli {
        cli::run_cli();
    } else if flags.about {
        print_about();
    } else if flags.help {
        print_usage();
    }
}
