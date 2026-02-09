use std::env;
use std::net::UdpSocket;
use std::time::{Duration};
use std::collections::HashSet;
use std::io::ErrorKind;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Использование: cargo run --bin client -- <tcp|udp>");
        return Ok(());
    }

    let mode = args[1].as_str();
    let socket = UdpSocket::bind("127.0.0.1:0")?;
    socket.set_read_timeout(Some(Duration::from_secs(1)))?;
    let server_addr = "127.0.0.1:9999";

    if mode == "tcp" {
        // === Handshake ===
        let mut handshake_attempts = 0;
        const MAX_HANDSHAKE_ATTEMPTS: usize = 5;

        let mut buf = [0u8; 1024];
        let handshake_successful = loop {
            println!("🟡 Отправка SYN... попытка {}", handshake_attempts + 1);
            socket.send_to(b"SYN", server_addr)?;
            handshake_attempts += 1;

            match socket.recv_from(&mut buf) {
                Ok((size, _)) => {
                    if &buf[..size] == b"SYN-ACK" {
                        println!("🟢 Получен SYN-ACK");
                        socket.send_to(b"ACK", server_addr)?;
                        println!("✅ Handshake завершён");
                        break true;
                    } else {
                        println!("⚠️ Получен неожиданный ответ во время handshake");
                    }
                }
                Err(ref e) if e.kind() == ErrorKind::WouldBlock => {
                    println!("⏰ Таймаут ожидания SYN-ACK");
                }
                Err(e) => {
                    eprintln!("❌ Ошибка при получении SYN-ACK: {}", e);
                    return Ok(());
                }
            }

            if handshake_attempts >= MAX_HANDSHAKE_ATTEMPTS {
                println!("❌ Handshake не удался после {} попыток", MAX_HANDSHAKE_ATTEMPTS);
                return Ok(());
            }
        };

        if !handshake_successful {
            return Ok(());
        }

        // === Передача сообщений с подтверждением ACK ===
        let messages = ["Hello", "From", "Rust", "With", "Retries"];
        let mut acks_received = HashSet::new();
        let mut attempts = vec![0; messages.len()];
        const MAX_RETRIES: usize = 5;

        while acks_received.len() < messages.len() {
            for (i, msg) in messages.iter().enumerate() {
                if acks_received.contains(&i) || attempts[i] >= MAX_RETRIES {
                    continue;
                }

                let seq = i as u8;
                let mut packet = vec![seq];
                packet.extend_from_slice(msg.as_bytes());

                println!("📤 Пакет Seq={} → '{}'", seq, msg);
                socket.send_to(&packet, server_addr)?;
                attempts[i] += 1;

                let mut ack_buf = [0u8; 1024];
                match socket.recv_from(&mut ack_buf) {
                    Ok((size, _)) => {
                        if size >= 4 && &ack_buf[..3] == b"ACK" && ack_buf[3] == seq {
                            println!("✅ Получен ACK для Seq={}", seq);
                            acks_received.insert(i);
                        } else {
                            println!("⚠️ Повреждённый или неверный ACK");
                        }
                    }
                    Err(ref e) if e.kind() == ErrorKind::WouldBlock => {
                        println!("⏰ Таймаут ожидания ACK для Seq={}", seq);
                    }
                    Err(e) => {
                        println!("❌ Ошибка при ожидании ACK: {}", e);
                    }
                }
            }
        }

        println!("🎉 Все пакеты успешно подтверждены!");
    } else {
        // === UDP Mode: простая отправка без подтверждения ===
        for msg in ["Hi", "from", "UDP", "client"].iter() {
            let mut packet = vec![0x00];
            packet.extend_from_slice(msg.as_bytes());
            socket.send_to(&packet, server_addr)?;
            println!("📤 UDP: Sent '{}'", msg);
        }
    }

    Ok(())
}
