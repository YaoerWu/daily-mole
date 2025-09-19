use std::ops::Deref;

use reqwest::{
    blocking::{Client, ClientBuilder},
    header::{HeaderMap, HeaderValue},
};

pub struct MoleClient {
    client: Client,
}
impl MoleClient {
    pub fn new() -> Self {
        let mut headers = HeaderMap::new();
        headers.insert(
            "accept",
            HeaderValue::from_static("application/json, text/plain, */*"),
        );
        headers.insert(
            "user-agent",
            HeaderValue::from_static(concat!(
                "Mozilla/5.0 (Linux; Android 9; GM1900 Build/PQ3B.190801.04011825; wv) ",
                "AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 ",
                "Chrome/91.0.4472.114 Mobile Safari/537.36 ",
                "useragent_app Html5Plus/1.0 (Immersed/24.0)",
            )),
        );
        headers.insert(
            "x-requested-with",
            HeaderValue::from_static("com.taomee.mifan"),
        );
        headers.insert("sec-fetch-site", HeaderValue::from_static("cross-site"));
        headers.insert("sec-fetch-mode", HeaderValue::from_static("cors"));
        headers.insert("sec-fetch-dest", HeaderValue::from_static("empty"));
        headers.insert("accept-encoding", HeaderValue::from_static("gzip, deflate"));
        headers.insert(
            "accept-language",
            HeaderValue::from_static("zh-CN,zh;q=0.9,en-US;q=0.8,en;q=0.7"),
        );

        let client = ClientBuilder::new()
            .default_headers(headers)
            .build()
            .unwrap();

        Self { client }
    }
}
impl Deref for MoleClient {
    type Target = Client;

    fn deref(&self) -> &Self::Target {
        &self.client
    }
}
