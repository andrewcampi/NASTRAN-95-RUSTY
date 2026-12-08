//! Binary entry point generated deterministically by Rusty (Etch Labs).

fn main() {
    let mut ctx = nastran_core::commons::Context::new();
    nastran_core::chkfil::run(&mut ctx);
    print!("{}", ctx.io.take_stdout());
}
