enum Status {
    Rich = 1,
    Poor = 2,
}

#[test]
fn enum_test() {
    println!("Rich is {}", Status::Rich as isize);

    let status = Status::Poor;

    match status {
        Status::Rich => println!("The rich have lots of money!"),
        Status::Poor => println!("The poor have no money..."),
    }
}
mod status {
    //将 desc 字段定义为 &'static str 有几个重要的原因，特别是在定义枚举或常量时。以下是详细解释：
    // 1. 避免生命周期问题

    // 在Rust中，引用类型（如 &str）必须有一个明确的生命周期，以确保引用的有效性。如果你不使用 &'static str，而是使用普通的 &str，那么你需要为每个引用指定一个具体的生命周期，这可能会导致复杂的生命周期管理问题。
    // 2. 全局常量和字符串字面量

    // 字符串字面量在Rust中本身就是 &'static str 类型，这意味着它们在程序的整个生命周期内都是有效的。将 desc 定义为 &'static str 可以直接使用字符串字面量，而不需要额外的生命周期标注。
    // 3. 性能优化

    // 静态生命周期的数据在程序启动时初始化，并且在程序终止时销毁。这意味着这些数据在内存中是常驻的，访问这些数据时不需要进行额外的生命周期检查，从而提高了性能。
    // 4. 简化代码

    // 使用 &'static str 可以简化代码，避免复杂的生命周期管理和资源释放问题。这对于定义全局常量和枚举特别有用。
    #[derive(Debug)]
    pub enum StatusEnum {
        Enable {
            code: i32,
            desc: &'static str,
            bool_value: bool,
        },
        Disable {
            code: i32,
            desc: &'static str,
            bool_value: bool,
        },
    }

    impl StatusEnum {
        pub fn code(&self) -> i32 {
            match self {
                StatusEnum::Enable { code, .. } => *code,
                StatusEnum::Disable { code, .. } => *code,
            }
        }

        pub fn desc(&self) -> &'static str {
            match self {
                StatusEnum::Enable { desc, .. } => desc,
                StatusEnum::Disable { desc, .. } => desc,
            }
        }

        pub fn bool_value(&self) -> bool {
            match self {
                StatusEnum::Enable { bool_value, .. } => *bool_value,
                StatusEnum::Disable { bool_value, .. } => *bool_value,
            }
        }

        pub fn get_enum_by_desc(desc: &str) -> Option<StatusEnum> {
            match desc {
                "启用" => Some(StatusEnum::Enable {
                    code: 1,
                    desc: "启用",
                    bool_value: true,
                }),
                "禁用" => Some(StatusEnum::Disable {
                    code: 0,
                    desc: "禁用",
                    bool_value: false,
                }),
                _ => None,
            }
        }

        pub fn get_enum_by_code(code: i32) -> Option<StatusEnum> {
            match code {
                1 => Some(StatusEnum::Enable {
                    code: 1,
                    desc: "启用",
                    bool_value: true,
                }),
                0 => Some(StatusEnum::Disable {
                    code: 0,
                    desc: "禁用",
                    bool_value: false,
                }),
                _ => None,
            }
        }
    }

    #[test]
    fn status_enum_test() {
        let enable_status = StatusEnum::Enable {
            code: 1,
            desc: "启用",
            bool_value: true,
        };
        let disable_status = StatusEnum::Disable {
            code: 0,
            desc: "禁用",
            bool_value: false,
        };

        println!("Enable status: {:?}", enable_status);
        println!("Disable status: {:?}", disable_status);

        let found_status_by_desc = StatusEnum::get_enum_by_desc("启用");
        println!("Found status by desc: {:?}", found_status_by_desc);

        let found_status_by_code = StatusEnum::get_enum_by_code(1);
        println!("Found status by code: {:?}", found_status_by_code);
    }
}
