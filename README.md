# Umweltplakettendrucker

🇩🇪 Deutsch · [🇬🇧 English](README.en.md)

Kleines Desktop-Programm (Rust/egui) für Windows, Linux und macOS, das **Kennzeichen auf Blanko-Umweltplaketten** druckt. Es gibt drei Modi:

- **Plakettenbogen** mit mehreren Plaketten für Laser- oder Tintendrucker (eine PDF-Seite = ein Bogen)
- **Einzelplakette**: eine bereits abgetrennte Plakette auf einem A4-Trägerblatt bzw. einer Schablone (eine PDF-Seite = eine Plakette)
- **Etikettenrolle** für Etikettendrucker (eine PDF-Seite = ein Etikett)

Unter Windows wird **direkt aus dem Programm** auf den ausgewählten Drucker gedruckt. Wahlweise, und unter Linux und macOS immer, entsteht ein PDF in Originalgröße.

> Gedruckt wird nur das Kennzeichen, und zwar auf echte, offizielle Blanko-Plaketten. Die Plakette selbst erzeugt das Programm nicht.

## Download

Die fertigen Programmdateien liegen unter **[Releases](https://github.com/areadox/Umweltplakettendrucker/releases/latest)**:

| System | Datei |
|---|---|
| Windows (64 Bit) | `umweltplakettendrucker-windows-x86_64.exe` |
| Linux (64 Bit) | `umweltplakettendrucker-linux-x86_64` |
| macOS (Apple Silicon) | `umweltplakettendrucker-macos-aarch64` |
| macOS (Intel) | `umweltplakettendrucker-macos-x86_64` |

Eine Installation ist nicht nötig: Datei herunterladen und starten.

- **Linux:** Vorher ausführbar machen mit `chmod +x umweltplakettendrucker-linux-x86_64`.
- **macOS:** Die Datei ist nicht von Apple signiert. Sie muss ausführbar gemacht werden (`chmod +x …`). Beim ersten Start einmal per Rechtsklick → „Öffnen“ starten oder die Quarantäne entfernen: `xattr -d com.apple.quarantine umweltplakettendrucker-macos-*`.
- **Windows:** SmartScreen kann beim ersten Start warnen, weil die Datei nicht signiert ist. Mit „Weitere Informationen“ → „Trotzdem ausführen“ geht es weiter.

## Updates

Beim Start fragt das Programm im Hintergrund nach, ob es auf GitHub eine neuere Version gibt. Wenn ja, erscheint oben eine grüne Leiste:

1. **„Jetzt aktualisieren“** lädt die passende Datei für Ihr System herunter und ersetzt das Programm.
2. **„Jetzt neu starten“** startet die neue Version.

Einstellungen, Kalibrierung und Protokoll bleiben dabei erhalten. Oben rechts stehen die installierte Version und ein ⟳-Knopf, mit dem Sie jederzeit selbst nach Updates suchen können. Dieselbe Suche gibt es im Menü **Info**. Ohne Internet passiert nichts weiter, das Programm lässt sich normal benutzen.

Das Programm nutzt die Zertifikate und die Proxy-Einstellungen des Systems (`HTTPS_PROXY`). Updates funktionieren deshalb auch in Firmennetzen.

## Funktionen

- **Direktdruck** (Windows) über die Windows-Druckschnittstelle (GDI), ohne Umweg über einen PDF-Viewer. Der Drucker wird im Programm ausgewählt und je Modus gespeichert: Bogen und Einzelplakette teilen sich einen Drucker, die Rolle hat einen eigenen.
- **Einzug wählbar** (Windows): Unter der Druckerauswahl steht eine Liste mit den Fächern, die der Drucker selbst meldet, zum Beispiel „Manueller Einzug“, „Fach 1“ oder „Mehrzweckfach“. Die Wahl wird zusammen mit dem Drucker je Modus gespeichert. Mit „Druckereinstellung“ bleibt der Einzug so, wie er im Treiber eingestellt ist. Wechseln Sie den Drucker, springt der Einzug auf „Druckereinstellung“ zurück, weil die Fächer zu jedem Drucker anders heißen.
- Das Programm übergibt dem Treiber die Papiergröße: A4 für Plakettenbogen und Trägerblatt, die Etikettgröße für die Rolle. Es rechnet in echten Millimetern und berücksichtigt dabei den nicht bedruckbaren Rand des Druckers, eine Skalierung findet nicht statt.
- Bevor gedruckt wird, prüft das Programm, ob der Druck auf die Seite passt, die der Treiber tatsächlich angelegt hat. Wenn nicht, erscheint eine Meldung mit beiden Maßen, statt dass der Drucker ein leeres Blatt ausgibt.
- „Als PDF“ steht weiterhin als Alternative zur Verfügung, zum Beispiel zum Archivieren oder zum Prüfen.

- Kennzeichen eingeben (Enter = hinzufügen), Plakettenfarbe 4/3/2 und eine optionale Bemerkung angeben
- Warteschlange mit beliebig vielen Kennzeichen; reicht der Bogen nicht, geht es auf dem nächsten Bogen weiter
- **Startposition**: angebrochene Bögen weiterverwenden. Die nächste freie Position merkt sich das Programm automatisch, sie lässt sich auch per Klick in der Bogenvorschau setzen
- Die Schriftgröße passt sich automatisch an, sodass auch lange Kennzeichen ins Feld passen
- **Bogen-Layout** frei einstellbar (Spalten, Reihen, Abstände, Kennzeichenfeld)
- **Kalibrierung**: Druckerversatz in mm plus Testdruck auf Normalpapier
- **Druckprotokoll** `druckprotokoll.csv` (Datum, Uhrzeit, Kennzeichen, Plakette, Bogen, Position, Bemerkung), öffnet direkt in Excel
- Hinweis bei ungewöhnlichem Kennzeichenformat
- Update-Funktion über GitHub-Releases
- **Deutsch und Englisch**: Beim ersten Start richtet sich die Sprache nach dem System. Umschalten geht oben rechts mit **DE/EN** oder im Menü **Info**. Die Testdrucke und das Protokoll folgen ebenfalls der gewählten Sprache.
- Menü **Info** mit **Hilfe** (auch mit **F1**), **Über**, Update-Suche und Sprachwahl

## Einzelplakette (abgetrennte Plakette)

Gedacht für Bögen, von denen die Plaketten einzeln abgetrennt werden. So ein Bogen ist danach nicht mehr vollständig und lässt sich nicht mehr sauber einziehen.

1. Oben **„Druck auf: Einzelplakette“** wählen.
2. Unter **Layout & Kalibrierung** auf **„Schablone / Trägerblatt drucken“** klicken und auf normalem Papier oder etwas dickerem Papier (z. B. 120 g) ausdrucken. Das Blatt zeigt den Plakettenkreis, das Kennzeichenfeld, Eckmarken und einen Pfeil für die Einzugsrichtung. Dieses Trägerblatt können Sie immer wieder verwenden.
3. Die Plakette **samt Trägerpapier** genau auf den Kreis legen. Am Rand mit zwei Streifen ablösbarem Klebeband fixieren, zum Beispiel Malerkrepp oder Post-it-Klebeband. Nicht über das Kennzeichenfeld kleben.
4. Das Trägerblatt mit dem Pfeil voran in den **manuellen Einzug bzw. Mehrzweckschacht** legen. Unter „Einzug“ dasselbe Fach wählen und drucken.
5. Beim ersten Mal ein Musterkennzeichen drucken und die Abweichung unter *Kalibrierung* als Versatz eintragen. Der Versatz gilt nur für diesen Modus.

Bei mehreren Kennzeichen wird pro Plakette eine Seite gedruckt. Legen Sie die Plaketten nacheinander auf.

Tintenstrahldrucker sind hier unkritischer. Beim Laserdrucker wird die Plakette in der Fixiereinheit heiß. Probieren Sie es erst mit einer einzelnen Plakette aus. Sie sollte sich nicht wellen, und das Klebeband sollte halten.

## Etikettenrolle (Etikettendrucker)

1. Oben **„Druck auf: Etikettenrolle“** wählen.
2. Unter **Layout & Kalibrierung** die Etikettgröße eintragen. Gemeint ist das ganze Etikett auf der Rolle, nicht nur die Plakette. Dazu kommt die Lage der Plakettenmitte darauf.
3. Im **Windows-Druckertreiber** des Etikettendruckers dieselbe Etikettgröße einstellen. Bei Zebra, Brother und ähnlichen Geräten heißt das meist „Papierformat“ oder „Etikettenvorrat“. Außerdem dort die Etikettenerkennung (Lücke bzw. Schwarzmarke) passend zur Rolle einstellen.
4. Einen Testdruck auf ein leeres Etikett machen und den Versatz eintragen. Der Etikettendrucker hat einen eigenen Versatz, getrennt vom Bogen-Drucker.
5. Beim Drucken pro Kennzeichen genau ein Etikett. Es gibt keine Startposition.

Bei Thermotransferdruckern ein Farbband verwenden, das zum Plakettenmaterial passt (meist Harz oder Wachs/Harz). So ist der Druck wisch- und wetterfest.

**Welcher Drucker passt?** Geeignet ist ein **Thermotransferdrucker mit Farbband**. Ein reiner **Thermodirektdrucker** ohne Farbband schwärzt nur wärmeempfindliches Thermopapier, auf normalem Plakettenmaterial erscheint damit nichts. Das Programm schickt eine Seite in der eingestellten Etikettgröße an den Treiber, ab Werk 90 × 90 mm, maximal so breit, wie der Drucker drucken kann. Ob die Plakettenrolle für Ihren Drucker gedacht ist, sagt der Plakettenlieferant.

**Nicht geeignet: DYMO LabelWriter 550 / 5XL.** Beide drucken im Thermodirektverfahren, und sie akzeptieren nur Original-DYMO-Rollen mit Chip. Plakettenrollen lassen sich damit also nicht bedrucken.

Die Einstellungen für Bogen und Rolle werden getrennt gespeichert. Beim Wechsel des Modus geht also nichts verloren, auch nicht die nächste freie Bogenposition.

## Angebrochene Bögen

Dieser Abschnitt gilt nur für Bögen, bei denen die abgezogenen Plaketten das Trägerblatt **nicht** zerteilen. Werden die Plaketten abgetrennt, nehmen Sie den Modus **Einzelplakette**.

Der Bogen geht immer **ganz** durch den Drucker. Das Programm druckt nur auf die freien Positionen, die belegten bleiben im PDF leer.

- Den Bogen immer **gleich herum** einlegen wie beim ersten Druck. Welche Kante zuerst eingezogen wird und welche Seite oben liegt, hängt vom Drucker ab. Am besten markieren Sie eine Ecke mit einem Pfeil.
- Am besten den **manuellen Einzug bzw. Mehrzweckschacht** verwenden und ihn im Programm unter „Einzug“ auswählen. Dort ist der Papierweg gerade, und im Treiber lässt sich als Papiersorte „Etiketten“ einstellen.
- An Stellen, wo Plaketten schon abgezogen sind, können die Ränder der restlichen Plaketten hochstehen. Bei Laserdruckern kann so ein Bogen in der Fixiereinheit hängen bleiben. Ränder deshalb vorher glatt streichen. Bögen mit hochstehenden oder losen Plaketten nicht mehr durchschicken.

## Selbst bauen

```
cargo build --release
```

Die fertige Datei liegt dann unter `target/release/umweltplakettendrucker` (unter Windows mit `.exe`). Die Schrift ist eingebettet, weiter wird nichts benötigt.

Unter Linux braucht man zum Bauen die üblichen Entwicklerpakete für egui, zum Beispiel unter Debian/Ubuntu:

```
sudo apt install libxkbcommon-dev libgl1-mesa-dev libxcursor-dev libxrandr-dev libxi-dev libwayland-dev
```

Den Windows-Druckcode kann man auch unter Linux oder macOS auf Typfehler prüfen:

```
RUSTFLAGS="--cfg gdi_check" cargo check
```

## Release erstellen

1. Die Version in `Cargo.toml` erhöhen, zum Beispiel auf `0.0.5`, und auf `main` pushen.
2. Auf GitHub unter **Actions → „Release“ → „Run workflow“** klicken und das Feld „Tag“ leer lassen.
3. Der Workflow liest die Version aus `Cargo.toml` und legt den Tag `v0.0.5` auf dem aktuellen `main` an. Danach baut er Windows, Linux und macOS (Apple Silicon und Intel) und veröffentlicht das Release mit allen Dateien.

Ein Release lässt sich auch anders anlegen: über einen gepushten Tag (`v0.0.5` oder `0.0.5`) oder als Release direkt auf GitHub. In beiden Fällen baut der Workflow die Dateien automatisch. Passt der Tag nicht zur Version in `Cargo.toml`, bricht er ab.

Fehlen die Dateien an einem bestehenden Release, startet man „Run workflow“ mit dem Tag dieses Releases. Dann wird nachgebaut.

Die Dateinamen im Release müssen mit `src/update.rs` übereinstimmen, denn die Update-Funktion sucht genau nach diesen Namen.

## Einrichtung Plakettenbogen (einmalig)

1. Reiter **Layout & Kalibrierung** öffnen. Der Bogen-Modus ist aktiv.
2. Am echten Bogen mit dem Lineal ausmessen und eintragen:
   - Spalten und Reihen
   - Mitte der ersten Plakette (oben links), gemessen von der linken bzw. oberen Papierkante
   - Abstand von Mitte zu Mitte, waagerecht und senkrecht
   - Lage des Kennzeichenfelds relativ zur Plakettenmitte (nur falls nötig, siehe unten)
3. Den Drucker auswählen und den **Testdruck auf Normalpapier** drucken. Nur wenn Sie stattdessen über „Als PDF“ drucken: im Druckdialog **„Tatsächliche Größe“ / 100 %** wählen.
4. Den Testdruck auf einen Plakettenbogen legen und gegen das Licht halten. Weicht er ab, den Versatz unter *Kalibrierung Drucker* eintragen und erneut testen.

## Standardwerte

Der Durchmesser der Plakette ist in der **35. BImSchV, Anhang 1 (Plakettenmuster)** festgelegt, Lage und Größe des Schriftfelds sind am echten Plakettenbogen gemessen. Die Maße der Plakette und des Schriftfelds gelten für alle Modi:

| Wert | Standard | Herkunft |
|---|---|---|
| Plakettendurchmesser | 80 mm | 35. BImSchV, Anhang 1 |
| Schriftfeld (Kennzeichenfeld) | 56 × 18 mm | am Plakettenbogen gemessen (weißes Feld); die 35. BImSchV nennt 60 × 20 mm |
| Feldmitte unter der Plakettenmitte | 15,25 mm | am Plakettenbogen gemessen; die Verordnung zeigt die Lage nur als Zeichnung |
| Bogengröße | 206 × 304,5 mm (kein A4) | am Plakettenbogen gemessen: 2 × 3 Felder ohne Rand |
| Felder auf dem Bogen | 2 Spalten × 3 Reihen, je 103 × 101,5 mm | am Plakettenbogen gemessen |
| Lage der Plaketten | mittig im Feld: erste Mitte 51,5 / 50,75 mm, Raster 103 × 101,5 mm | daraus berechnet |
| Etikett auf der Rolle | 90 × 90 mm, Plakette mittig | Schätzung, an die Rolle anpassen |
| Einzelplakette auf dem Trägerblatt | Mitte 105 / 70 mm | frei gewählt, passt zur gedruckten Schablone |

Wie die Plaketten auf Bogen oder Rolle angeordnet sind, legt der jeweilige Hersteller fest. Die Bogenwerte stammen von einem gemessenen Bogen. Haben Ihre Bögen ein anderes Format oder einen Rand, tragen Sie die Werte unter „Layout & Kalibrierung“ ein.

Der Bogen ist kein A4-Format: Er ist 206 mm breit, also schmaler als A4, aber 304,5 mm lang. Alles Gedruckte liegt trotzdem innerhalb der ersten 297 mm. Im Direktdruck meldet das Programm dem Treiber deshalb **A4**, denn das versteht jeder Treiber. Am besten legen Sie den Bogen in den manuellen Einzug bzw. Mehrzweckschacht und wählen dieses Fach im Programm unter „Einzug“.

Unter „Layout & Kalibrierung“ lässt sich das **„Papierformat für den Drucker“** umstellen:

| Einstellung | Bedeutung |
|---|---|
| A4 (empfohlen) | Der Treiber bekommt A4 gemeldet. |
| Bogenformat (benutzerdefiniert) | Der Treiber bekommt 206 × 304,5 mm gemeldet. Nur sinnvoll, wenn der Treiber eigene Größen unterstützt. |
| Druckereinstellung | Das Programm gibt kein Format vor, es gilt die Einstellung im Treiber. |

Mit dem Knopf **„Standardwerte“** unter „Layout & Kalibrierung“ lassen sich alle Maße jederzeit auf diese Werte zurücksetzen. Ein bereits gespeicherter Modus und die nächste freie Position bleiben dabei erhalten.

## Dateien

| Datei | Inhalt |
|---|---|
| `plakettendruck.json` | Modus, Drucker, Layout (Bogen, Einzelplakette, Rolle), Kalibrierung je Modus, nächste freie Position |
| `druckprotokoll.csv` | Druckprotokoll |

Wo die Dateien liegen:

| System | Ordner |
|---|---|
| Windows | neben der `.exe` (portabel) |
| Linux | `~/.config/umweltplakettendrucker/` |
| macOS | `~/Library/Application Support/Umweltplakettendrucker/` |

PDFs werden im Temp-Ordner des Systems abgelegt.

## Hinweis zum Protokoll

Ein Eintrag wird geschrieben, sobald der Druckauftrag an den Drucker übergeben bzw. das PDF erzeugt ist. Das Programm kann nicht feststellen, ob der Druck tatsächlich erfolgreich war. Ging ein Druck schief, setzen Sie die Startposition einfach zurück.

## Versionen

- **0.0.7**: Fehler behoben: Seit 0.0.4 hat der Direktdruck des Plakettenbogens bei manchen Treibern (z. B. Brother) ein leeres Blatt ausgegeben, weil das Sonderformat falsch an den Treiber übergeben wurde. Jetzt wird A4 gemeldet, umstellbar unter „Papierformat für den Drucker“. Außerdem prüft das Programm vor dem Druck, ob der Inhalt auf die Seite des Treibers passt.
- **0.0.6**: Papiereinzug wählbar (Windows): Liste mit den Fächern des Druckers, gespeichert je Modus.
- **0.0.5**: Schriftfeld am echten Plakettenbogen nachgemessen: 56 × 18 mm, Mitte 15,25 mm unter der Plakettenmitte (vorher 60 × 20 mm, 11,5 mm). Noch unveränderte Schätzwerte früherer Versionen (A4-Raster 95 × 90 mm, altes Schriftfeld) werden beim Start automatisch durch die neuen Standardwerte ersetzt; selbst eingetragene Werte und der Druckerversatz bleiben.
- **0.0.4**: Standardwerte für den Plakettenbogen: 2 × 3 Felder à 103 × 101,5 mm, Bogen 206 × 304,5 mm. Das Trägerblatt für Einzelplaketten ist jetzt fest A4, und in der Oberfläche heißt der Modus „Plakettenbogen“ statt „A4-Bogen“.
- **0.0.3**: Standardwerte für Plakette und Schriftfeld nach 35. BImSchV (Ø 80 mm, Schriftfeld 60 × 20 mm)
- **0.0.2**: Menü „Info“ mit Hilfe und „Über“, Deutsch und Englisch, Updates über Systemzertifikate und Proxy
- **0.0.1**: erste Version mit Bogen, Einzelplakette, Etikettenrolle, Direktdruck, Protokoll und Update-Funktion

## Unterstützen

Wenn Ihnen das Programm hilft, freue ich mich über einen Kaffee: [ko-fi.com/areadox](https://ko-fi.com/areadox) – freiwillig und ohne Gegenleistung.

## Lizenz

[MIT](LICENSE), © 2026 areadox.

Die eingebettete Schrift DejaVu Sans Bold steht unter einer eigenen freien Lizenz, siehe `assets/DejaVu-LICENSE.txt`.
