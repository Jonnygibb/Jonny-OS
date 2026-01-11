# Jonny OS!

This project contains the beginnings of an operating system written in rust. Not a complicated operating system mind, but just enough to start learning the building blocks that make up one.

# Things I've learnt so far

I'll be making notes along the way of things that I found interesting or that I'd like to revisit.

## Rust Diverging Functions

To make a standalone binary, the standard rust library must be disabled since there will be no standard library initially in this new OS. That means there will be no panic_handler as default. The function below is the initial panic_handler of jonny_os.

```rust
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
```

This function loops indefinitely if a panic occurs. The return type ! indicates that this function will never return, which is expected. Thats called a diverging function.

## Name Mangling

Most systems look for a _start() function to be the entry point for a program. If the compiler was left to its own devices, it would generate a totally unique, garbage namesake for the function. Using the no_mangle option prevents this.

```rust
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    loop{}
}
```