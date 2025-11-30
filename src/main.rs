mod utils;

use crate::utils::DeviceStateExt;
use adb_client::{ADBServer, DeviceLong, DeviceShort, RustADBError};
use serde_json::{Value, json};
use techne::server::tool::{bool, optional, string, tool};
use techne::server::{self, Server};

use std::env;
use std::io::{self, Cursor};
use std::net::{Ipv4Addr, SocketAddrV4};
use std::string::FromUtf8Error;

#[tokio::main]
pub async fn main() -> io::Result<()> {
    let server = Server::new("adb", env!("CARGO_PKG_VERSION"));
    let transport = server::transport(env::args()).await?;

    let tools = [
        tool(devices, bool("long", "List more device properties"))
            .name("devices")
            .description("List devices connected to adb"),
        tool(
            logcat,
            optional(string("device", "The device to connect to")),
        )
        .name("logcat")
        .description("Read recent logcat logs"),
    ];

    server.tools(tools).run(transport).await
}

async fn devices(long: bool) -> Result<Value, Error> {
    let mut server = ADBServer::new(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 5037));
    Ok(if long {
        Value::Array(
            server
                .devices_long()?
                .into_iter()
                .map(
                    |DeviceLong {
                         identifier,
                         state,
                         usb,
                         product,
                         model,
                         device,
                         transport_id,
                     }| {
                        json!({
                            "identifier": identifier,
                            "state": state.as_str(),
                            "usb": usb,
                            "product": product,
                            "model": model,
                            "device": device,
                            "transport_id": transport_id,
                        })
                    },
                )
                .collect(),
        )
    } else {
        Value::Array(
            server
                .devices()?
                .into_iter()
                .map(|DeviceShort { identifier, state }| {
                    json!({
                        "identifier": identifier,
                        "state": state.as_str(),
                    })
                })
                .collect(),
        )
    })
}

async fn logcat(device: Option<String>) -> Result<String, Error> {
    let mut server = ADBServer::new(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 5037));
    let mut device = if let Some(device) = device {
        server.get_device_by_name(&device)
    } else {
        server.get_device()
    }?;
    let mut buf = [0; 4096];
    let mut cursor = Cursor::new(&mut buf[..]);
    match device.get_logs(&mut cursor) {
        adb_client::Result::Err(RustADBError::IOError(e))
            if e.kind() == io::ErrorKind::WriteZero => {}
        result => result?,
    }
    let position = cursor.position() as usize;
    Ok(String::from_utf8(buf[..position].to_vec())?)
}

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("adb error: {0}")]
    Adb(#[from] RustADBError),
    #[error("utf8 error: {0}")]
    Utf8(#[from] FromUtf8Error),
}
