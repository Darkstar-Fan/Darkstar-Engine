use std::fs;
use std::io::{self, Write};

fn main() {
    println!("==========================================");
    println!(" DARKSTAR ENGINE (DST) v0.1");
    println!(" Mario & Luigi: Abenteuer Bowser (3DS)");
    println!("==========================================");

    loop {
        println!("\nWas moechtest du tun?");
        println!(" [1] Dekompilieren (DB.dat -> ausgabe.dst)");
        println!(" [2] Kompilieren (ausgabe.dst -> DB_modded.dat)");
        println!(" [3] Beenden");
        print!("\nDeine Wahl (1-3): ");
        io::stdout().flush().unwrap();

        let mut eingabe = String::new();
        io::stdin().read_line(&mut eingabe).expect("Fehler beim Lesen!");

        match eingabe.trim() {
            "1" => decompile(),
            "2" => compile(),
            "3" => {
                println!("Bis zum naechsten Mal!");
                break;
            }
            _ => println!("Bitte nur 1, 2 oder 3 eingeben!"),
        }
    }
}

// TEIL 1: Liest DB.dat aus und erstellt ausgabe.dst
fn decompile() {
    let daten: Vec<u8> = fs::read("DB.dat").expect("DB.dat wurde nicht gefunden!");
    let mut pos = 0x00009E54;
    let mut gesamt_text = String::new();
    let mut anzahl = 0;

    while pos + 0x28 < daten.len() {
        let name_roh = String::from_utf8_lossy(&daten[pos..pos + 16]);
        let name = name_roh.split('\0').next().unwrap_or("").trim();

        let gueltiger_name = name.len() >= 3
            && name.chars().next().unwrap().is_ascii_alphabetic()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !name.starts_with("UITM");

        if gueltiger_name {
            let hp = u16::from_le_bytes([daten[pos + 0x22], daten[pos + 0x23]]);
            let pow = u16::from_le_bytes([daten[pos + 0x24], daten[pos + 0x25]]);
            let def = u16::from_le_bytes([daten[pos + 0x26], daten[pos + 0x27]]);

            if hp > 0 && hp < 10000 && pow < 1000 && def < 1000 {
                let block = format!(
                    "ENEMY \"{}\" @offset(0x{:X}) {{\n HP = {}\n POW = {}\n DEF = {}\n}}\n\n",
                    name, pos, hp, pow, def
                );
                gesamt_text.push_str(&block);
                anzahl += 1;
                pos += 0x40;
                continue;
            }
        }
        pos += 4;
    }

    fs::write("ausgabe.dst", gesamt_text).expect("Fehler beim Speichern!");
    println!("Decompile fertig! {} Gegner in ausgabe.dst gespeichert.", anzahl);
}

// TEIL 2: Liest deine veränderte ausgabe.dst und baut DB_modded.dat
fn compile() {
    let mut daten: Vec<u8> = fs::read("DB.dat").expect("DB.dat nicht gefunden!");
    let dst_text = fs::read_to_string("ausgabe.dst").expect("ausgabe.dst nicht gefunden!");
    let mut aktuelles_offset: usize = 0;

    for zeile in dst_text.lines() {
        let z = zeile.trim();

        if z.starts_with("ENEMY") {
            if let Some(teil) = z.split("@offset(0x").nth(1) {
                if let Some(hex) = teil.split(')').next() {
                    aktuelles_offset = usize::from_str_radix(hex, 16).unwrap_or(0);
                }
            }
        } else if z.starts_with("HP =") && aktuelles_offset > 0 {
            let wert: u16 = z.replace("HP =", "").trim().parse().unwrap();
            let bytes = wert.to_le_bytes();
            daten[aktuelles_offset + 0x22] = bytes[0];
            daten[aktuelles_offset + 0x23] = bytes[1];
        } else if z.starts_with("POW =") && aktuelles_offset > 0 {
            let wert: u16 = z.replace("POW =", "").trim().parse().unwrap();
            let bytes = wert.to_le_bytes();
            daten[aktuelles_offset + 0x24] = bytes[0];
            daten[aktuelles_offset + 0x25] = bytes[1];
        } else if z.starts_with("DEF =") && aktuelles_offset > 0 {
            // DEINE AUFGABE: Schreibe hier genauso wie bei POW den Wert an +0x26 und +0x27 zurück!
             let wert: u16 = z.replace("DEF =", "").trim().parse().unwrap();
            let bytes = wert.to_le_bytes();
            daten[aktuelles_offset + 0x26] = bytes[0];
            daten[aktuelles_offset + 0x27] = bytes[1];

        }
    }

    fs::write("DB_modded.dat", &daten).expect("Fehler beim Speichern!");
    println!("Compile fertig! DB_modded.dat wurde erfolgreich erstellt!");
}

