macro_rules! my_macro {
    () => {
        println!("Check out my macro!");
    };
}

fn main() {
    // TODO: Fix the macro call.
    // We add the '!' to tell Rust "This is a macro expansion".
    my_macro!();
}