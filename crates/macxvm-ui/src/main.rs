// MacXVM - manager entry point (Apache-2.0)
// https://github.com/shadow-x78/macxvm

fn main() {
    if let Err(error) = macxvm_ui::run_manager() {
        eprintln!("macxvm-ui: {error}");
        std::process::exit(1);
    }
}
