mod guess;
mod num_demo;
mod tuple_demo;
mod array_demo;
mod struct_demo;
mod vec_demo;
mod hash_map_demo;
mod panic_demo;
mod closures_demo;
mod iterator_demo;
mod console_logger;
mod smart_pointers;
mod get_token;


fn main() {

    //panic_demo::panic_demo_match();
    //panic_demo::panic_demo_unwrap();
    // panic_demo::panic_demo_expect();
    //panic_demo::read_username_from_file().unwrap();
    panic_demo::propagating_panic().unwrap();
}

