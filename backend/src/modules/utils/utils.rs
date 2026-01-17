use env_logger::{Builder, Env};

pub fn print_title() {
    let teminal_clear = "\x1B[2J\x1B[1;1H";
    let white = "\x1b[1;37m";
    let green = "\x1b[1;32m";
    let reset = "\x1b[0m";
    let art = r#"
         __          __  __  __    _____ _         
   _____/ /_  __  __/ /_/ /_/ /__ / ___/(_)___ ___ 
  / ___/ __ \/ / / / __/ __/ / _ \\__ \/ / __ `__ \
 (__  ) / / / /_/ / /_/ /_/ /  __/__/ / / / / / / /
/____/_/ /_/\__,_/\__/\__/_/\___/____/_/_/ /_/ /_/
"#;

    print!("{teminal_clear}");
    println!("{green}{art}{reset}");
    println!("Made in Rust 🦀 by {white}@jofmar00{reset}!")
}

pub fn init_logger() {
    let env = Env::default().default_filter_or("info");
    let mut builder = Builder::from_env(env);
    builder
        .default_format()
        .format_target(false)
        .format_timestamp_secs()
        .init();
}