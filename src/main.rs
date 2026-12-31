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
        if bytes == 0 {
            eprintln!("No new bytes received!");
            continue;
        }

        let protocol = buffer[0] >> 4; // Right shift high nibble to low nibble to use them

        match protocol {
            4 => {
                let ihl = buffer[0] & 0x0F; // 0x0F gives me 0000 1111
                let header_length = ihl * 4; // Each word has 4 bytes
                if ihl < 5 || bytes < header_length as usize {
                    eprintln!("Dropping malformed IPv4 packet");
                    continue;
                }
            }
            6 => {
                eprintln!("Ignoring IPv6 packet");
              continue;
            }
            _ => {
                eprintln!("Ignoring unknown L3 protocol!");
                continue;
            }
        }

        eprintln!("Read {} bytes from protocol IPv{}: {:x?}", bytes, protocol, &buffer[..bytes]);
    }

    // Ok(())
}