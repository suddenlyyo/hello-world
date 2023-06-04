use std::sync::Mutex;
use lazy_static::lazy_static;

lazy_static! {
    static ref MY_STRUCT: Mutex<MyStruct> = Mutex::new(
        MyStruct{
        my_property: String::new(),
        my_int_property: 1,
        my_vec:Vec::new(),
    });
}

#[test]
fn test_update() {
    // 获取 MutexGuard 对象
    let mut my_struct = MY_STRUCT.lock().unwrap();

    // 使用结构体的方法来修改多个属性值
    my_struct.update_properties("new value", 10);

    // 直接修改属性值
    my_struct.my_property = "another value".to_string();
    my_struct.my_int_property = 20;
}

struct MyStruct {
    my_property: String,
    my_int_property: u32,
    my_vec: Vec<i32>,
}

impl MyStruct {
    fn update_properties(&mut self, prop1: &str, prop2: u32) {
        self.my_property = prop1.to_string();
        self.my_int_property = prop2;

        // 在属性值修改时进行一些计算
        self.my_vec.push(self.my_int_property as i32);
    }
}