# Native Remote-Abnahme

Der manuelle Workflow `gui-explore.yml` bereitet mit `remote_target=true` den
isolierten Linux-Testendpunkt vor: Der Job `remote_target` startet pro Lauf einen
GitHub-gehosteten Ubuntu-Runner mit frischem Benutzer `tester` und eigenem
`sshd` auf Loopback, erreichbar über den TCP-Relay `bore.pub`. Beide Jobs leiten
die Relay-Ports per HMAC aus einem gemeinsamen Secret und der Run-ID ab; die
macOS-Seite prüft den gepinnten Host-Schlüssel (`StrictHostKeyChecking yes`).
Der Relay ist für den Daemon zu langsam; der Linux-Job legt deshalb das
Daemon-Archiv des geprüften Batches bereit, und die macOS-Seite prüft es per
SHA-256 gegen das DMG-Bundle, bevor sie es entpackt.
Er verwendet den bestehenden DMG und dessen
passenden Linux-Daemon; kein erneuter App- oder Daemon-Build. Der SSH-Alias
`zaplex-test` lässt sich über „Add a host“ aus der SSH-Konfiguration importieren.

## Kriterien vor dem Lauf

1. Der übertragene Daemon stimmt per SHA-256 mit dem DMG-Bundle überein.
2. Der importierte Host öffnet im persistenten Modus eine echte Remote-Shell.
   Ein dort gesetzter Marker und die Shell-PID werden vor dem Trennen festgehalten.
3. Nach Trennen und Wiederverbinden bleiben Marker, Arbeitsverzeichnis und
   Shell-PID erhalten. Ein neu gestarteter Shellprozess erfüllt dieses Kriterium nicht.
4. Claude Code und Codex antworten auf je eine harmlose, begrenzte Anfrage in
   der Zaplex-Remote-Sitzung. API-Testprofile belegen weder Abo-Anzeige noch
   Kontingentfenster oder Abo-Routing.
5. Originalaufnahmen vor und nach den Aktionen zeigen den tatsächlichen Zustand.
   Ein erfolgreicher Infrastrukturjob allein gilt nicht als Produktabnahme.
6. Cleanup beendet ausschließlich Prozesse dieses Laufs und verschiebt seine
   Daten in den Papierkorb des isolierten Testbenutzers. Vorhandene Zaplex-Daten
   oder ein abweichender Eigentümer führen zum Abbruch statt zum Überschreiben.

## Belege und Grenzen

Remote-Modus lädt ausschließlich konstruierte Metadaten und Cleanup-Fakten
hoch. Rohe Screenshots, SSH-Konfiguration, Schlüssel und Logs sind kein
öffentliches CI-Artefakt. Originalaufnahmen werden über den freigegebenen
GUI-Bedienzugang privat abgeholt und vor einer Veröffentlichung geprüft.
Der Zugang endet nach zehn Minuten; der Job führt auch bei Fehlern Cleanup aus.
Das Ziel lebt nur für einen Lauf: Der Cleanup hinterlässt eine Endmarke, danach
beendet der Linux-Job Tunnel und `sshd`. Ohne Endmarke (etwa bei verlorenem
macOS-Runner) begrenzt das Job-Timeout die Laufzeit.

Die Ownership-, Endmarken- und Relay-Prüfungen laufen auf Linux mit
`python3 script/macos/gui-tests/remote-target-tests`, im Workflow vor dem Start
des Ziels.
