use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::Manager;
use std::error::Error;
use std::time::Duration;
use tokio::time;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Create the manager and get the first available adapter
    let manager = Manager::new().await?;
    let adapters = manager.adapters().await?;
    let central = match adapters.into_iter().next() {
        Some(a) => a,
        None => {
            eprintln!("No Bluetooth adapters found");
            return Ok(());
        }
    };

    // Start scanning for devices
    central.start_scan(ScanFilter::default()).await?;

    // Give the adapter some time to discover devices
    time::sleep(Duration::from_secs(2)).await;

    // Print discovered peripherals: address and local name (if available)
    let peripherals = central.peripherals().await?;
    if peripherals.is_empty() {
        println!("No devices discovered");
    } else {
        for p in peripherals {
            let addr = p.address();
            let name = p.properties().await?.and_then(|props| props.local_name);
            match name {
                Some(n) => println!("Discovered device: {} - {}", addr, n),
                None => println!("Discovered device: {}", addr),
            }
        }
    }

    Ok(())
}