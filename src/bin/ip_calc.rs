use std::net::Ipv4Addr;

fn print_bits(label: &str, value: u32) {
    println!(
        "{label:<10} {:08b} {:08b} {:08b} {:08b}",
        (value >> 24) & 0xff,
        (value >> 16) & 0xff,
        (value >> 8) & 0xff,
        value & 0xff,
    );
}
/*
cargo run --bin ip_calc
*/
fn main() {
    let server_ip = Ipv4Addr::new(192, 168, 10, 70);
    let netmask = Ipv4Addr::new(255, 255, 255, 192);

    let ip = u32::from(server_ip);
    let mask = u32::from(netmask);

    let network = ip & mask;
    let broadcast = network | !mask;

    println!("IP:        {server_ip}");
    println!("Netmask:   {netmask}");
    println!("Network:   {}", Ipv4Addr::from(network));
    println!("Broadcast: {}", Ipv4Addr::from(broadcast));
    println!();

    print_bits("IP", ip);
    print_bits("MASK", mask);
    print_bits("NETWORK", network);
    print_bits("!MASK", !mask);
    print_bits("BROADCAST", broadcast);
}