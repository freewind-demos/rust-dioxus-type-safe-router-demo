# Rust Dioxus 类型安全路由 Demo

## 简介

演示 Dioxus Router：用 Rust `enum` + `Routable` 派生定义路由，`Link` / `Outlet` / 嵌套 `layout` 组织多页应用。导航目标在编译期检查，避免字符串 URL 拼写错误。

## 快速开始

### 环境要求

- Rust 稳定版 + Cargo
- **Dioxus 0.7** + **dx CLI 0.7.x**
- `wasm32-unknown-unknown` 目标
- 依赖 `dioxus` 的 `router` feature（0.7 起 Router 并入主 crate，无需单独 `dioxus-router`）

### 运行

```bash
cd rust-dioxus-type-safe-router-demo
dx serve --web
```

验证编译：

```bash
cargo check --features web
```

## 注意事项

- 浏览器地址栏会随 `Link` 点击变化，可直接刷新 `/user/42` 等路径
- `Route` 枚举变体名必须与对应组件函数名一致

## 教程

### 关键概念

Dioxus Router 类似 React Router，但路由表是 Rust 枚举。`#[derive(Routable)]` 宏读取 `#[route("/path")]` 属性生成 URL 匹配逻辑。

`Link { to: Route::UserDetail { user_id: 42 } }` — `to` 是枚举值，不是字符串。重构路由时编译器会指出所有需同步修改的调用点。

### Demo 原理

路由结构：

- `/` → `Home`（嵌套在 `AppLayout` 内）
- `/user/:user_id` → `UserDetail`，动态参数注入 props
- `/settings` → `Settings`

`App` 组件提供共享导航栏；`Router::<Route> {}` 根据 URL 渲染 `Home` / `UserDetail` / `Settings`。

### 关键代码解读

```rust
#[derive(Clone, Debug, PartialEq, Routable)]
enum Route {
    #[route("/user/:user_id")]
    UserDetail { user_id: usize },
}
```

URL `/user/42` 匹配时，Dioxus 自动调用 `UserDetail(user_id: 42)`。

```rust
Link { to: Route::UserDetail { user_id: 42 }, "用户 42" }
```

改路由路径只需改 enum 上的 `#[route(...)]`，所有 `Link` 的 `to:` 若未同步更新会在编译时报错。

## 本 Demo 展示的能力

- `Routable` 枚举定义路由表
- 动态路由参数（`:user_id`）
- 类型安全的 `Link` 导航
- `use_navigator().push()` 编程式跳转
