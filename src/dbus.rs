use tokio::time::{Duration, sleep};
use zbus::{Connection, Error, Result};

#[zbus::proxy(
    interface = "net.hadess.SensorProxy",
    default_service = "net.hadess.SensorProxy",
    default_path = "/net/hadess/SensorProxy"
)]
pub trait Sensor {
    fn claim_accelerometer(&self) -> zbus::Result<()>;

    #[zbus(property)]
    fn has_accelerometer(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn accelerometer_orientation(&self) -> zbus::Result<String>;
}

pub async fn wait_for_accelerometer(conn: &Connection) -> Result<SensorProxy<'_>> {
    // A cached proxy retains its initialization error if the service starts late.
    let proxy = SensorProxy::builder(conn)
        .cache_properties(zbus::proxy::CacheProperties::No)
        .build()
        .await?;
    let mut waiting = false;

    loop {
        match proxy.has_accelerometer().await {
            Ok(true) => match proxy.claim_accelerometer().await {
                Ok(()) => return SensorProxy::new(conn).await,
                Err(err) if service_missing(&err) => (),
                Err(err) => return Err(err),
            },
            Ok(false) => (),
            Err(err) if service_missing(&err) => (),
            Err(err) => return Err(err),
        }

        if !waiting {
            eprintln!("Waiting for an accelerometer from iio-sensor-proxy...");
            waiting = true;
        }
        sleep(Duration::from_secs(5)).await;
    }
}

fn service_missing(err: &Error) -> bool {
    let name = match err {
        Error::MethodError(name, ..) => name.as_str(),
        Error::FDO(err) => {
            return matches!(
                err.as_ref(),
                zbus::fdo::Error::ServiceUnknown(_) | zbus::fdo::Error::NameHasNoOwner(_)
            );
        }
        _ => return false,
    };
    matches!(
        name,
        "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner"
    )
}
