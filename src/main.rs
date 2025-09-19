use anyhow::Result;
use chrono::{Duration, Local};
use std::{
    fs::File,
    io::{BufReader, BufWriter},
    path::{Path, PathBuf},
    thread,
};
mod api;
mod client;
use crate::{api::User, client::MoleClient};
struct Users {
    users: Vec<User>,
    path: PathBuf,
}
impl Users {
    pub fn new(path: PathBuf) -> Self {
        Users {
            users: vec![],
            path,
        }
    }
    pub fn load(&mut self) -> Result<()> {
        let path = &self.path;
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let users = serde_json::from_reader(reader)?;
        self.users = users;
        Ok(())
    }
    fn save(&self) -> Result<()> {
        let file = File::create(&self.path)?;
        let writer = BufWriter::new(file);
        serde_json::to_writer_pretty(writer, &self.users)?;
        Ok(())
    }
    pub fn login(&mut self, client: &MoleClient) {
        let users = &mut self.users;
        for user in users {
            if !user.check_login(client).unwrap_or(false) {
                user.login(689, client).expect("登录失败");
                assert!(user.check_login(client).expect("未知异常"));
                println!("{user}登录成功");
            }
        }
        self.save().unwrap();
    }
    pub fn daily(&mut self, client: &MoleClient) {
        let users = &mut self.users;
        for user in users {
            if let Ok(v) = user.check_daily(client) {
                if !v {
                    let gold = user.daily(client).unwrap();
                    println!("{user}今日签到成功，获得 {gold} 金币");
                } else {
                    println!("{user}今日已签到");
                }
            } else {
                println!("{user}今日检查失败，尝试重新登录");
                match user.login(689, client) {
                    Ok(_) => println!("{user}登录成功"),
                    Err(_) => {
                        println!("{user}已跳过");
                        continue;
                    }
                }
                if let Ok(v) = user.check_daily(client) {
                    if !v {
                        let gold = user.daily(client).unwrap();
                        println!("{user}今日签到成功，获得 {gold} 金币");
                    } else {
                        println!("{user}今日已签到");
                    }
                } else {
                    println!("{user}已跳过");
                }
            }
        }
    }
}
fn main() {
    let path = Path::new("user.json");
    let client = MoleClient::new();
    let mut users = Users::new(path.into());
    let _ = users.load();
    if let Ok(user) = std::env::var("MOL_USER")
        && let Ok(password) = std::env::var("MOL_PASS")
    {
        let user = User::new(user, password);
        if !users.users.contains(&user) {
            users.users.push(user);
        }
    }
    if users.users.is_empty() {
        panic!("没有用户 尝试使用环境变量MOL_USER和MOL_PASS设置用户")
    }

    users.login(&client);

    loop {
        users.daily(&client);
        sleep();
    }
}
fn sleep() {
    // ====== 计算下一个 8 点 ======
    let now = Local::now();
    let today_eight = now
        .date_naive()
        .and_hms_opt(8, 0, 0)
        .unwrap()
        .and_local_timezone(Local)
        .unwrap();

    let next_eight = if now < today_eight {
        today_eight
    } else {
        // 如果已经过了今天 8 点，就取明天 8 点
        today_eight + Duration::days(1)
    } + Duration::seconds(60 * 30);

    let sleep_duration = (next_eight - now).to_std().unwrap();
    println!("现在时间 {now}, 下次执行在 {next_eight}, 休眠 {sleep_duration:?}");

    thread::sleep(sleep_duration);
}
