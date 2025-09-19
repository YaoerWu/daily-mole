use std::{fmt::Display, str::FromStr};

use crate::client::MoleClient;
use anyhow::{Result, bail};
use reqwest::Url;
use serde::{Deserialize, Serialize};

const API_BASE: &str = "https://mifan.61.com/api/v1/";

#[derive(Debug, Serialize, Deserialize)]
struct CachedInfo {
    cookie: String,
    token: String,
}
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct User {
    username: String,
    password: String,
    cached: Option<CachedInfo>,
}
impl PartialEq for User {
    fn eq(&self, other: &Self) -> bool {
        self.username == other.username
    }
}
impl User {
    pub fn new(user: String, password: String) -> Self {
        Self {
            username: user,
            password,
            cached: None,
        }
    }
}
impl Display for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.username)?;
        Ok(())
    }
}
#[derive(Debug, Deserialize)]
struct NoneResponse {
    pub code: i32,
    pub data: String,
}
#[derive(Debug, Deserialize)]
struct ErrResponse {
    pub code: i32,
    pub status: String,
    pub message: String,
}
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Response<T> {
    Success(T),
    None(NoneResponse),
    Err(ErrResponse),
}
impl<T> Response<T> {
    pub fn result(self) -> Result<T> {
        match self {
            Response::Success(v) => Result::Ok(v),
            Response::None(err_response) => {
                bail!("code: {}, err: {}", err_response.code, err_response.data)
            }
            Response::Err(err_response) => {
                bail!(
                    "code: {}, status: {}, err: {}",
                    err_response.code,
                    err_response.status,
                    err_response.message
                )
            }
        }
    }
}

#[derive(Debug, Deserialize)]
struct LoginCheckResponse {
    pub account: String,
}
impl User {
    pub fn check_login(&self, client: &MoleClient) -> Result<bool> {
        if let Some(CachedInfo { cookie, token }) = &self.cached {
            let response = client
                .post(Url::from_str(API_BASE).unwrap().join("profile").unwrap())
                .header("content-type", "application/json;charset=utf-8")
                .header("cookie", cookie)
                .header("authorization", token)
                .send()?
                .json::<Response<LoginCheckResponse>>()?
                .result()?;
            Ok(!response.account.is_empty())
        } else {
            Ok(false)
        }
    }
}

#[derive(Debug, Deserialize)]
struct LoginResponse {
    pub token: String,
}
impl User {
    pub fn login(&mut self, gid: i32, client: &MoleClient) -> Result<()> {
        let response = client
            .post(Url::from_str(API_BASE).unwrap().join("login").unwrap())
            .header("content-type", "application/x-www-form-urlencoded")
            .body(format!(
                "gid={gid}&uid={}&password={}&tad=&encrypt=true",
                self.username, self.password
            ))
            .send()?;
        let cookie = response.headers().get("set-cookie").cloned();
        let token = response.json::<Response<LoginResponse>>()?.result()?.token;
        let cookie = cookie.unwrap().to_str().unwrap()[..44].to_owned();
        self.cached = Some(CachedInfo { cookie, token });
        Ok(())
    }
}
#[derive(Debug, Deserialize)]
struct DailyCheckResponse {
    pub data: i32,
}
impl User {
    pub fn check_daily(&self, client: &MoleClient) -> Result<bool> {
        let Some(CachedInfo { cookie, token }) = &self.cached else {
            bail!("check_daily流程错误")
        };
        let response = client
            .get(
                Url::from_str(API_BASE)
                    .unwrap()
                    .join("event/dailysign/status/")
                    .unwrap(),
            )
            .header("cookie", cookie)
            .header("authorization", token)
            .send()?
            .json::<Response<DailyCheckResponse>>()?
            .result()?;
        Ok(response.data == 1)
    }
}
#[derive(Debug, Deserialize)]
struct DailyResponse {
    pub gold: i32,
}
impl User {
    pub fn daily(&self, client: &MoleClient) -> Result<i32> {
        let Some(CachedInfo { cookie, token }) = &self.cached else {
            bail!("daily流程错误")
        };
        let response = client
            .post(
                Url::from_str(API_BASE)
                    .unwrap()
                    .join("event/dailysign/")
                    .unwrap(),
            )
            .header("content-type", "application/json;charset=utf-8")
            .header("cookie", cookie)
            .header("authorization", token)
            .send()?
            .json::<Response<DailyResponse>>()?
            .result()?;
        Ok(response.gold)
    }
}
