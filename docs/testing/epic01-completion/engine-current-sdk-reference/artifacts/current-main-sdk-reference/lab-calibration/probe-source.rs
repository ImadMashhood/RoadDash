fn main() {
    let path=std::env::args().nth(1).expect("private output report path");
    if let Err(error)=road_dash::biomechanics::lab::run(std::path::Path::new(&path)) {
        eprintln!("Actual linked current SDK lab: {error}");
        std::process::exit(2);
    }
}
