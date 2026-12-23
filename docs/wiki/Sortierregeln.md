# Sortierregeln

Sortierregeln räumen den Desktop auf. Bilder kommen zu Bildern, Dokumente zu Dokumenten.

> **Wichtig:** Dabei werden Dateien **wirklich verschoben**. Solange du nichts einschaltest und nicht auf **Jetzt sortieren** klickst, passiert nichts.

![Die Sortierregeln](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/de/04-sort-rules.png)

> **Zeigt ein Panel einen Ordner, der auf dem Desktop liegt?** In Version 2.3.100 schalte dann vorher die Regeln **Folders** und **Other** aus. Sonst wird auch dieser Ordner verschoben, und das Panel findet ihn nicht mehr.

## Erst testen, dann sortieren

1. Klicke links auf **Sortierregeln**.
2. Klicke auf **Dateinamen testen …** und gib einen Namen ein, zum Beispiel `rechnung.pdf`. Das Programm zeigt, wohin die Datei käme. Verschoben wird nichts.
3. Passt eine Regel nicht, wähle sie aus und klicke auf **Ein / aus** oder **Bearbeiten**.
4. Klicke auf **Jetzt sortieren**.

Mit **Automatisch sortieren** werden auch neue Dateien auf dem Desktop laufend einsortiert.

## Die mitgelieferten Regeln

Ihre Namen sind auch in der deutschen Fassung englisch.

| Regel | Was sie erfasst |
|---|---|
| Folders | Ordner |
| Images, Videos, Audio | Bilder, Videos, Musik |
| Documents | PDF, Word, Excel, PowerPoint, Text |
| Archives | ZIP und andere gepackte Dateien |
| Installers | Programme und Installationsdateien |
| Shortcuts | Verknüpfungen |
| Code | Programmdateien von Entwicklern |
| Other | alles, wofür keine andere Regel passt |

Möchtest du Verknüpfungen auf dem Desktop behalten, schalte **Shortcuts** aus. Da **Other** alles Übrige nimmt, schalte dann auch diese Regel aus.

## Eine eigene Regel

1. Klicke auf **+ Neue Regel** und gib einen Namen ein, zum Beispiel „Rechnungen“.
2. Trage die Dateiendungen ein, zum Beispiel `.pdf`.
3. Gib das Ziel-Panel an. Gibt es noch keines mit diesem Namen, legt das Programm es beim Sortieren an.
4. Klicke auf **Speichern**.

Eigene Regeln haben Vorrang vor den mitgelieferten.

## Was auf dem Desktop bleibt

Ab der Version nach 2.3.100 bleiben diese Dinge immer liegen:

- Ordner, die ein Panel gerade anzeigt
- versteckte Dateien und Systemdateien
- unfertige Downloads, außer eine eigene Regel nennt ihre Endung

## Alles wieder zurück

Vor jedem Sortieren merkt sich das Programm, wo deine Dateien lagen.

1. In Version 2.3.100: Schalte **Automatisch sortieren** aus, sonst räumt das Programm die Dateien nach wenigen Sekunden wieder weg.
2. Klicke links auf **Backups**.
3. Wähle einen Stand aus und klicke auf **Dieses Backup wiederherstellen**.

Es werden fünf automatische Stände aufgehoben. Der Stand von vor dem allerersten Sortieren bleibt immer dabei.

Ab der Version nach 2.3.100 bleiben selbst angelegte Backups, bis du sie löschst. Nach dem Wiederherstellen ist **Automatisch sortieren** aus, damit die Dateien liegen bleiben. Du kannst es danach wieder einschalten.

Ein Backup merkt sich nur **Orte und Einstellungen, nicht den Inhalt**. Gelöschte Dateien holt es nicht zurück und es ersetzt keine Datensicherung.
