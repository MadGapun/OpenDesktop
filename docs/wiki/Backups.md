# Backups

Ein Backup merkt sich, **wo** deine Dateien auf dem Desktop lagen und wie das Programm eingestellt war. Den Inhalt der Dateien sichert es **nicht**. Gelöschte Dateien holt es nicht zurück, und es ersetzt keine Datensicherung.

Das Programm legt selbst eins an, bevor es sortiert, ein Layout lädt, ein Panel entfernt oder Tabs verändert.

## Selbst eins anlegen

1. Klicke links auf **Backups**.
2. Wähle **Backup erstellen**.

![Das Menü Backups](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/90-backup-menu.png)

Unter den ersten beiden Einträgen stehen die vorhandenen Backups, das neueste zuerst. Vorn steht statt des Datums eine lange Zahl, dahinter auf Englisch der Anlass:

| Anlass | Bedeutung |
|---|---|
| Before auto-sort | vor dem Sortieren |
| Before applying layout | vor dem Laden eines Layouts |
| Before removing panel | vor dem Entfernen eines Panels |
| Before changing tabs | vor einer Änderung an Tabs |
| Before restore | vor einer Wiederherstellung |
| Manual backup | von dir angelegt |

## Wiederherstellen

1. Klicke links auf **Backups** und dann auf den gewünschten Stand.
2. Wähle **Dieses Backup wiederherstellen**.
3. Bestätige die englische Frage mit **Ja**.

![Backup wiederherstellen](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/91-backup-restore.png)

Panels, Aussehen und Sortierregeln sind danach wieder wie damals, und sortierte Dateien liegen wieder auf dem Desktop. Vorhandene Dateien werden dabei nie überschrieben. Konnte etwas nicht zurück, sagt es dir das Programm.

> **Version 2.3.100:** War **Automatisch sortieren** eingeschaltet, räumt das Programm die Dateien nach wenigen Sekunden wieder weg. Klicke deshalb gleich nach dem Wiederherstellen links auf **Sortierregeln** und schalte **Automatisch sortieren** aus, falls es an ist.

## Löschen

Wähle im selben Menü **Dieses Backup löschen** und bestätige mit **Ja**. Deine Dateien bleiben erhalten.

## Wie viele werden aufgehoben?

Fünf. Der Stand von vor dem allerersten Sortieren bleibt immer dabei. Auch selbst angelegte zählen mit.
