use bluest;
use futures_lite::stream::StreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let adapter = bluest::Adapter::default().await.ok_or("Bluetooth adapter not found")?;
    adapter.wait_available().await?;
    println!("Start scan...");
    let mut scan = adapter.scan(&[]).await?;
    println!("Scan started...");
    while let Some(discovered_device) = scan.next().await {
        println!(
       "{}{}: {:?}",
       discovered_device.device.name().as_deref().unwrap_or("(unknown)"),
       discovered_device
           .rssi
           .map(|x| format!(" ({}dBm)", x))
           .unwrap_or_default(),
       discovered_device.adv_data.services
   );
    }

    Ok(())
}
