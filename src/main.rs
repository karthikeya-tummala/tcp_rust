use tun::AbstractDevice;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    create_tunnel()?;

    Ok(())
}

fn create_tunnel() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = tun::Configuration::default();
    config
        .address((10,0,0,9))
        .netmask((255, 255, 255, 0))
        .destination((10,0,0,1))
        .up();

    let dev = tun::create(&config)?;

    let tunnel_name = dev.tun_name()?;

    println!("tunnel: {}", tunnel_name);
    let mut buffer = [0_u8; 1504];
    loop {
        let bytes = dev.recv(&mut buffer)?;
        let protocol = buffer[0] >> 4;
        eprintln!("Read {} bytes from protocol IPv{}: {:x?}", bytes, protocol, &buffer[..bytes]);
    }

    // Ok(())
}