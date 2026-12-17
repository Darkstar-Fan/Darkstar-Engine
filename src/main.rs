use std::fs;

fn main() {
    let daten: Vec<u8> = fs::read("DB.dat").expect("DB.dat wurde nicht gefunden!");

    let mut pos = 0x00009E54;
    let mut gesamt_text = String::new();
    let mut anzahl = 0;

    // Wandert sicher bis kurz vor das Ende der Datei
    while pos + 0x28 < daten.len() {
        // 1. Namen bis zum allerersten Null-Byte (\0) sauber abschneiden
        let name_roh = String::from_utf8_lossy(&daten[pos..pos + 16]);
        let name = name_roh.split('\0').next().unwrap_or("").trim();

        // 2. Prüfen, ob der Name gültig ist (mind. 3 Zeichen, startet mit Buchstabe, kein Item)
        let gueltiger_name = name.len() >= 3
            && name.chars().next().unwrap().is_ascii_alphabetic()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !name.starts_with("UITM");

        if gueltiger_name {
            let hp = u16::from_le_bytes([daten[pos + 0x22], daten[pos + 0x23]]);
            let pow = u16::from_le_bytes([daten[pos + 0x24], daten[pos + 0x25]]);

            // DEINE AUFGABE: Lies hier genauso DEF bei +0x26 und +0x27 aus!
            let def = u16::from_le_bytes([daten[pos + 0x26], daten[pos + 0x27]]) ;

            // 3. Prüfen, ob die Kampfwerte realistisch sind (kein Text-Müll)
            if hp > 0 && hp < 10000 && pow < 1000 && def < 1000 {
                let block = format!(
                    "ENEMY \"{}\" @offset(0x{:X}) {{\n HP = {}\n POW = {}\n DEF = {}\n}}\n\n",
                    name, pos, hp, pow, def
                );
                gesamt_text.push_str(&block);
                anzahl += 1;

                // Springt direkt hinter diesen Gegner-Block weiter, um Doppel-Treffer zu vermeiden
                pos += 0x40;
                continue;
            }
        }

        // Ansonsten 4 Bytes weitersuchen
        pos += 4;
    }

    fs::write("ausgabe.dst", gesamt_text).expect("Fehler beim Speichern!");
    println!("Fertig! {} echte Gegner wurden sauber gespeichert.", anzahl);
}
