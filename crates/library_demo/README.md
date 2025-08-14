# Library Demo

这是一个 Rust 库 crate 示例，用于演示如何创建可重用的库代码。

## 目录结构

```
src/
├── lib.rs        # 库的主入口文件
└── (其他模块文件)

tests/
└── integration_test.rs  # 集成测试文件
```

## 文件说明

### [lib.rs](src/lib.rs)

库的主入口文件，包含可导出的公共 API：

- `math` 模块 - 数学运算函数
  - [add()](src/lib.rs#L18-L20) - 加法函数
  - [subtract()](src/lib.rs#L31-L33) - 减法函数
  - [multiply()](src/lib.rs#L44-L46) - 乘法函数
  - [divide()](src/lib.rs#L57-L69) - 除法函数
- `utils` 模块 - 工具函数
  - [is_even()](src/lib.rs#L86-L88) - 判断偶数
  - [is_odd()](src/lib.rs#L100-L102) - 判断奇数
  - [average()](src/lib.rs#L113-L127) - 计算平均值

### [integration_test.rs](tests/integration_test.rs)

集成测试文件，用于测试库的公共 API：

- 测试数学运算函数的正确性
- 测试工具函数的正确性
- 测试边界条件和错误处理

## 使用方法

在其他项目中使用这个库：

1. 在 `Cargo.toml` 中添加依赖：

```toml
[dependencies]
library_demo = { path = "../library_demo" }
```

2. 在代码中导入并使用：

```rust
use library_demo::math::add;
use library_demo::utils::is_even;

fn main() {
    let result = add(2, 3);
    println!("2 + 3 = {}", result);
    
    let even = is_even(4);
    println!("4 is even: {}", even);
}
```

## 运行测试

```bash
# 运行单元测试
cargo test

# 运行文档测试
cargo test --doc

# 运行所有测试
cargo test --all
```

## 库 crate 最佳实践

1. **公共 API** - 使用 `pub` 关键字明确导出公共接口
2. **文档注释** - 为公共函数和模块添加文档注释
3. **模块组织** - 合理组织模块结构，便于维护和扩展
4. **测试覆盖** - 提供单元测试和集成测试确保代码质量
5. **版本管理** - 遵循语义化版本控制规范