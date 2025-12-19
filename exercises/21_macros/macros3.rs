// TODO: Fix the compiler error without taking the macro definition out of this
// module.
#[macro_use] // <--- This is the key. It exports macros from this module to the parent.
mod macros {
    macro_rules! my_macro {
        () => {
            println!("Check out my macro!");
        };
    }
}

fn main() {
    my_macro!();
}