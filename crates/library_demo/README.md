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

- `add` 函数 - 简单的加法函数示例
- (可以添加更多功能模块)

### [integration_test.rs](tests/integration_test.rs)

集成测试文件，用于测试库的公共 API：

- 测试 `add` 函数的正确性
- (可以添加更多集成测试)

## 使用方法

在其他项目中使用这个库：

1. 在 `Cargo.toml` 中添加依赖：

```toml
[dependencies]
library_demo = { path = "../library_demo" }
```

2. 在代码中导入并使用：

```rust
use library_demo::add;

fn main() {
    let result = add(2, 3);
    println!("2 + 3 = {}", result);
}
```

## 运行测试

```bash
# 运行单元测试
cargo test

# 运行特定测试
cargo test it_works
```

## 库 crate 最佳实践

1. **公共 API** - 使用 `pub` 关键字明确导出公共接口
2. **文档注释** - 为公共函数和模块添加文档注释
3. **模块组织** - 合理组织模块结构，便于维护和扩展
4. **测试覆盖** - 提供单元测试和集成测试确保代码质量
5. **版本管理** - 遵循语义化版本控制规范