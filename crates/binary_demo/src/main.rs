mod array_demo;
mod closures_demo;
mod console_logger;
mod guess;
mod hash_map_demo;
mod iterator_demo;
mod num_demo;
mod option_demo;
mod panic_demo;
mod smart_pointers;
mod struct_demo;
mod tuple_demo;
mod vec_demo;
mod future_demo;
mod sync_call_async;
mod lazy_static_demo;

#[macro_use]
extern crate lazy_static;
fn main() {
    //panic_demo::panic_demo_match();
    //panic_demo::panic_demo_unwrap();
    // panic_demo::panic_demo_expect();
      panic_demo::read_username_from_file().unwrap();
    //panic_demo::propagating_panic().unwrap();
}
