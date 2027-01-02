//! Steps of the `trainer-server` capability.

mod permanent_run;

use std::net::{SocketAddr, TcpListener};

use cucumber::{given, then, when};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

use crate::E2eWorld;
use crate::support::answer::{ask, get};
use crate::support::network::device_address;

const DEVICES: &str = "On other devices: http://";

#[given("the trainer is not running")]
fn not_running(world: &mut E2eWorld) {
    world.write_settings("");
}

#[given("the trainer is running")]
async fn running(world: &mut E2eWorld) {
    world.start_trainer().await;
    world.assert_running();
}

#[given("another program uses the trainer's port")]
fn other_program(world: &mut E2eWorld) {
    world.write_settings("");
    world.other_program = Some(TcpListener::bind(world.address()).unwrap());
}

#[given("the settings do not open the page to the network")]
fn closed(world: &mut E2eWorld) {
    world.write_settings("network: false\n");
}

#[given("the settings open the page to the local network")]
fn opened(world: &mut E2eWorld) {
    world.write_settings("network: true\n");
}

#[given("the page is open")]
async fn page_is_open(world: &mut E2eWorld) {
    let address = world.address();
    let mut browser = TcpStream::connect(address).await.unwrap();
    let request = format!("GET / HTTP/1.1\r\nHost: {address}\r\n\r\n");
    browser.write_all(request.as_bytes()).await.unwrap();
    assert_ne!(browser.read_u8().await.unwrap(), 0);
    world.browser = Some(browser);
}

#[when(regex = "^the user starts the trainer(?: again)?$")]
async fn start(world: &mut E2eWorld) {
    if world.port == 0 {
        world.write_settings("");
    }
    world.start_with(&[]).await;
}

#[when("another device of the local network opens the page")]
async fn device_opens(world: &mut E2eWorld) {
    let address = SocketAddr::from((device_address(), world.port));
    world.answer = get(address, "/").await.ok();
}

#[when("a page of another site sends a request to the trainer under a foreign host name")]
async fn foreign_request(world: &mut E2eWorld) {
    let host = format!("trainer.example:{}", world.port);
    let answer = ask(world.address(), &host, "GET /", "").await.unwrap();
    world.answer = Some(answer);
}

#[when("the user interrupts the trainer")]
async fn interrupt(world: &mut E2eWorld) {
    world.last_start().interrupt().await;
}

#[then("the trainer prints the link of its page")]
fn prints_link(world: &mut E2eWorld) {
    world.assert_running();
}

#[then("the page opens at that link")]
async fn page_opens(world: &mut E2eWorld) {
    assert_page(world.address()).await;
}

async fn assert_page(address: SocketAddr) {
    let answer = get(address, "/").await.unwrap();
    assert_eq!(answer.status, 200, "{}", answer.body);
    assert!(
        answer.body.contains("<title>typetrainer"),
        "{}",
        answer.body
    );
}

#[then("the second start prints the link of the running trainer and ends with success")]
fn second_start(world: &mut E2eWorld) {
    let link = format!("already running: http://{}\n", world.address());
    let second = world.last_start();
    assert_eq!(second.code, Some(0), "{}", second.errors);
    assert!(second.printed.contains(&link), "{}", second.printed);
}

#[then("the start fails and names the busy port")]
fn fails_with_port(world: &mut E2eWorld) {
    let reason = format!("port {} is used by another program", world.port);
    let start = world.last_start();
    assert_eq!(start.code, Some(1), "{}", start.printed);
    assert!(start.errors.contains(&reason), "{}", start.errors);
}

#[then("it says how to choose another port")]
fn says_how(world: &mut E2eWorld) {
    let errors = &world.last_start().errors;
    assert!(errors.contains("such as port: "), "{errors}");
    assert!(
        errors.contains("~/.config/typetrainer/config.yaml"),
        "{errors}"
    );
}

#[then("the device gets no answer")]
fn no_answer(world: &mut E2eWorld) {
    assert!(world.answer.is_none(), "{:?}", world.answer);
}

#[then("the trainer also prints the link for other devices")]
fn device_link(world: &mut E2eWorld) {
    world.assert_running();
    let printed = &world.last_start().printed;
    let mut links = printed
        .lines()
        .filter_map(|line| line.strip_prefix(DEVICES));
    world.device_address = links.next().map(|address| address.parse().unwrap());
    assert!(world.device_address.is_some());
}

#[then("the page opens at the link for other devices")]
async fn device_page_opens(world: &mut E2eWorld) {
    let address = world.device_address.unwrap();
    assert_eq!(address.ip(), device_address());
    assert_page(address).await;
}

#[then("the trainer refuses the request")]
fn refused(world: &mut E2eWorld) {
    assert_eq!(world.answer.as_ref().unwrap().status, 403);
}

#[then("the trainer ends with success")]
fn ended(world: &mut E2eWorld) {
    let start = world.last_start();
    assert_eq!(start.code, Some(0), "{}", start.errors);
}

#[then("a new start works at once")]
async fn starts_again(world: &mut E2eWorld) {
    world.start_trainer().await;
    world.assert_running();
}
