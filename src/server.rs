use std::net::UdpSocket;
use std::collections::{HashSet, BTreeMap};
use rand::Rng;

fn main() -> std::io::Result<()> {
    let socket = UdpSocket::bind("127.0.0.1:9999")?;
    let mut buf = [0u8; 1024];

    let mut handshakes = HashSet::new();               // отслеживаем клиентов с TCP-сессией
    let mut expected_seq: u8 = 0;                      // ожидаемый номер пакета
    let mut client_buffers: BTreeMap<u8, Vec<u8>> = BTreeMap::new(); // буфер для упорядоченной доставки

    println!("🚀 Сервер запущен. Ожидает соединений...");

    loop {
        let (size, src) = socket.recv_from(&mut buf)?;
        let packet = &buf[..size];

        // 💥 Симуляция потери пакета (20% шанс)
        if rand::thread_rng().gen_bool(0.2) {
            println!("🚫 Пакет от {} потерян (эмуляция)", src);
            continue;
        }

        // === Handshake ===
        if packet == b"SYN" {
            println!("🤝 Получен SYN от {}", src);
            socket.send_to(b"SYN-ACK", src)?;
        } else if packet == b"ACK" {
            println!("🔒 Handshake завершён с {}", src);
            handshakes.insert(src);
        }

        // === TCP-подобный режим ===
        else if handshakes.contains(&src) {
            let seq = packet[0];
            let data = packet[1..].to_vec();

            // 🎯 Отправляем ACK
            let ack = vec![b'A', b'C', b'K', seq];
            if rand::thread_rng().gen_bool(0.2) {
                println!("🚫 ACK для Seq={} потерян (эмуляция)", seq);
            } else {
                socket.send_to(&ack, src)?;
                println!("✅ ACK отправлен: Seq={}", seq);
            }

            // Буферизуем пакет
            client_buffers.insert(seq, data);

            // Выводим сообщения по порядку (если они подряд)
            while let Some(msg) = client_buffers.remove(&expected_seq) {
                println!("📥 Обработка по порядку: Seq={}, Msg={}", expected_seq, String::from_utf8_lossy(&msg));
                expected_seq = expected_seq.wrapping_add(1); // u8 оборачивается от 255 к 0
            }
        }

        // === UDP-подобный режим ===
        else {
            let mode_byte = packet[0];
            let msg = &packet[1..];
            println!("📨 UDP-сообщение от {}: Mode={}, Msg={}", src, mode_byte, String::from_utf8_lossy(msg));
        }
    }
}
