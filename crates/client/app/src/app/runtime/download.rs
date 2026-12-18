//! 原生客户端的下载连接，模型和更新共用本地 HTTP 代理。

#[cfg(feature = "android")]
use crate::platform::initialize_https;
use reqwest::Proxy;
use reqwest::blocking::Client;
use std::error::Error;
use std::time::Duration;

pub(crate) enum DownloadKind {
    Model,
    Update,
}

impl DownloadKind {
    pub(crate) fn client(self, proxy_port: &str) -> Result<Client, String> {
        #[cfg(feature = "android")]
        initialize_https()?;
        let mut builder = match self {
            Self::Model => Client::builder()
                .connect_timeout(Duration::from_secs(20))
                .timeout(Duration::from_secs(300))
                .user_agent("LeoCard model downloader"),
            Self::Update => Client::builder()
                .connect_timeout(Duration::from_secs(15))
                .timeout(Duration::from_secs(30 * 60))
                .user_agent(concat!("LeoCard/", env!("CARGO_PKG_VERSION"))),
        };
        let port = proxy_port.trim();
        if !port.is_empty() {
            let port = port
                .parse::<u16>()
                .ok()
                .filter(|port| *port != 0)
                .ok_or("下载代理端口须为 1 到 65535")?;
            let proxy = Proxy::all(format!("http://127.0.0.1:{port}"))
                .map_err(|error| error.to_string())?;
            builder = builder.proxy(proxy);
        }
        builder
            .build()
            .map_err(|error| format!("无法初始化下载连接：{}", error_details(&error)))
    }
}

pub(crate) fn error_details(error: &dyn Error) -> String {
    let mut details = error.to_string();
    let mut cause = error.source();
    while let Some(error) = cause {
        details.push_str("\n原因：");
        details.push_str(&error.to_string());
        cause = error.source();
    }
    details
}
