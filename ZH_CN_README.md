# rkery_server

[English](README.md) | [中文](ZH_CN_README.md)

`rkery_server` 是一个小型 HTTP 服务：它会定时从上游服务（当前支持：NapCat HTTP API）拉取 RKey，并通过接口对外提供“最新的 RKey”。

该项目按“可扩展 Provider 架构”组织：上游实现通过 `RkeyProvider` trait 抽象，后续可以很方便接入更多类型的上游（不止 NapCat）。

## 功能

- 每隔 `POLL_INTERVAL_SECS` 轮询上游（默认 5 秒）
- 最新 RKey 缓存在内存中
- HTTP API 获取最新 RKey
- 单行彩色日志：`[HH:MM:SS.mmm][LEVEL] ...`
- Provider 抽象，便于扩展其他上游

## 运行要求

- Rust stable 工具链
- 可访问的上游服务（例如 NapCat）

## 快速开始

1) 建议在项目根目录创建 `.env`，参考 `.env.example`。

2) 启动：

```bash
cargo run
```

3) 获取最新 RKey：

```bash
curl http://127.0.0.1:3000/rkey
```

如果服务尚未成功拉取过一次，会返回 HTTP 503：

```json
{"error":"rkey not ready"}
```

## 配置说明

本项目通过环境变量读取配置；如果存在本地 `.env` 文件，会自动加载。

通用配置：

- `R_KEY_SERVER_TYPE`
  - `napcat`（当前支持）
- `BIND_HOST`（默认：`0.0.0.0`）
- `BIND_PORT`（默认：`3000`）
- `POLL_INTERVAL_SECS`（默认：`5`）

NapCat 配置：

- `NAPCAT_HOST`（默认：`localhost`）
- `NAPCAT_PORT`（默认：`6234`）
- `NAPCAT_TOKEN`（必填）

日志配置：

- `RUST_LOG`（默认：`info,tower_http=info,axum=info,hyper=warn,reqwest=warn`）
  - 示例：`RUST_LOG=info`
  - 示例：`RUST_LOG=info,rkery_server=debug`

## HTTP 接口

- `GET /rkey`（也支持 `POST /rkey`）
- `GET /`（等同于 `/rkey`）
- `GET /health` -> `ok`

返回示例（已就绪时）：

```json
{
  "private_rkey": "&rkey=...",
  "group_rkey": "&rkey=...",
  "expired_time": 1774939458,
  "updated_time": "2026-03-31 13:54:18"
}
```

说明：

- `expired_time` 的计算方式：取 `private` 与 `group` 两条记录中 `(created_at + ttl)` 的较小值。
- `updated_time` 为本服务更新缓存时的本地时间字符串。

## 日志格式

日志为单行输出，并在支持 ANSI 的终端中显示彩色 Level：

```
[15:54:27.246][INFO] http server listening bind_addr="0.0.0.0:3000"
```

如果你把日志“开到 info”但仍然看到 debug：请检查 `RUST_LOG`，因为像 `rkery_server=debug` 这种“针对模块的规则”会覆盖全局级别。

## 项目结构

- `src/main.rs` - 启动入口：加载配置、构建 provider、启动轮询与 HTTP 服务
- `src/config/` - 环境变量配置
- `src/providers/` - 上游实现（NapCat / 未来更多 Provider）
- `src/poller.rs` - 定时拉取循环
- `src/state.rs` - 内存共享状态
- `src/api/` - HTTP 路由
- `src/logging.rs` - 单行日志格式化器

## 如何扩展新的上游 Provider

1) 在 `src/providers/` 下新增文件，实现 `RkeyProvider`。
2) 在 `src/providers/mod.rs` 中导出，并在 `build_provider()` 里按 `R_KEY_SERVER_TYPE` 选择。
3) 如果需要更清晰的类型枚举，可以扩展 `RkeyServerType` 的解析。

Provider 接口很小：

- `fn name(&self) -> &'static str`
- `async fn fetch_rkey(&self) -> anyhow::Result<Rkey>`

## 常见问题

- 返回 `503 rkey not ready`
  - 说明还没成功拉取过上游；检查上游地址、端口、token、网络等。
- 提示 `NAPCAT_TOKEN is empty`
  - 请在 `.env` 中配置 `NAPCAT_TOKEN`。
- “明明 info 还看到 debug”
  - 检查 `RUST_LOG` 是否包含 `rkery_server=debug`。

## License

GNU GENERAL PUBLIC LICENSE
