// 引入 Dioxus 预导入
use dioxus::prelude::*;
// 引入 Router 相关类型：Routable、Router、Link
use dioxus_router::prelude::*;

// 程序入口
fn main() {
    // 启动应用
    dioxus::launch(App);
}

// @rule 本 demo 演示 Rust enum 驱动的类型安全路由，禁止硬编码 URL 字符串导航
// 路由枚举：三个平级页面
#[derive(Clone, Debug, PartialEq, Routable)]
enum Route {
    // 首页 /
    #[route("/")]
    Home {},
    // 用户详情 /user/:user_id
    #[route("/user/:user_id")]
    UserDetail { user_id: usize },
    // 设置页 /settings
    #[route("/settings")]
    Settings {},
}

// 根组件：共享导航 + Router
#[component]
fn App() -> Element {
    rsx! {
        div {
            style: "font-family: system-ui, sans-serif; max-width: 640px; margin: 0 auto; padding: 24px;",
            h1 {
                style: "margin: 0 0 16px;",
                "Dioxus 类型安全路由 Demo"
            }
            // 导航栏：Link 的 to 接受 Route 枚举，编译期检查路径
            nav {
                style: "display: flex; gap: 12px; margin-bottom: 24px; padding-bottom: 12px; border-bottom: 1px solid #e2e8f0;",
                Link {
                    to: Route::Home {},
                    style: "color: #2563eb; text-decoration: none;",
                    "首页"
                }
                Link {
                    to: Route::UserDetail { user_id: 42 },
                    style: "color: #2563eb; text-decoration: none;",
                    "用户 42"
                }
                Link {
                    to: Route::Settings {},
                    style: "color: #2563eb; text-decoration: none;",
                    "设置"
                }
            }
            // Router 根据 URL 渲染对应页面组件
            Router::<Route> {}
        }
    }
}

// 首页
#[component]
fn Home() -> Element {
    rsx! {
        section {
            h2 { style: "margin-top: 0;", "首页 /" }
            p { "点击上方链接切换路由。URL 与 Route 枚举一一对应，改路径时编译器会报错。" }
        }
    }
}

// 用户详情页：路由参数 user_id 自动注入为 props
#[component]
fn UserDetail(user_id: usize) -> Element {
    // use_navigator 获取导航器，演示编程式跳转
    let navigator = use_navigator();

    rsx! {
        section {
            h2 { style: "margin-top: 0;", "用户详情 /user/{user_id}" }
            p { "路由参数 user_id = {user_id}，来自 URL 动态段，类型为 usize。" }
            // navigator.push 编程式导航
            button {
                style: "margin-right: 12px; padding: 6px 12px; cursor: pointer;",
                onclick: move |_| {
                    // push 返回 Option，用分号丢弃返回值以满足 onclick 闭包签名
                    navigator.push(Route::UserDetail { user_id: user_id + 1 });
                },
                "navigator.push → user {user_id + 1}"
            }
            Link {
                to: Route::UserDetail { user_id: user_id + 1 },
                style: "color: #2563eb;",
                "Link → user {user_id + 1}"
            }
        }
    }
}

// 设置页
#[component]
fn Settings() -> Element {
    rsx! {
        section {
            h2 { style: "margin-top: 0;", "设置 /settings" }
            p { "这是第三个独立页面，三个页面共用 App 里的导航栏。" }
        }
    }
}
