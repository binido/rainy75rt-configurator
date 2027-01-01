fn main() {
    clap::Command::new(env!("CARGO_PKG_NAME"))
        .version(env!("CARGO_PKG_VERSION"))
        .about("Rainy 75 RT diagnostics (device access is not implemented)")
        .arg_required_else_help(true)
        .get_matches();
}
