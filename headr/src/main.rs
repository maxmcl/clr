use headr;

fn main() {
    println!("{:?}", headr::Config::get_args().unwrap());
    /*
    match headr::Config::get_args().and_then(|config| config.head()) {
        Ok(value) => print!("{}", value),
        Err(e) => eprintln!("{}", e),
    }
    */
}
