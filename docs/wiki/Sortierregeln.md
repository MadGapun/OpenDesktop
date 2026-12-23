# Sortierregeln

Sortierregeln räumen den Desktop auf. Bilder kommen zu Bildern, Dokumente zu Dokumenten.

> **Wichtig:** Dabei werden Dateien **wirklich verschoben**. Solange du nichts einschaltest und nicht auf **Jetzt sortieren** klickst, passiert nichts.

![Die Sortierregeln](https://raw.githubusercontent.com/MadGapun/OpenDesktop/v2.3.100/docs/images/de/04-sort-rules.png)

> **Zeigt ein Panel einen Ordner, der auf dem Desktop liegt?** In Version 2.3.100 schalte dann vorher die Regeln **Folders** und **Other** aus. Sonst wird auch dieser Ordner verschoben, und das Panel findet ihn nicht mehr.

## Erst testen, dann sortieren

1. Klicke links auf **Sortierregeln**.
2. Klicke auf **Dateinamen testen …** und gib einen Namen ein, zum Beispiel `rechnung.pdf`. Klicke auf **Speichern**. Das Programm zeigt, wohin die Datei käme. Verschoben wird nichts.

   ![Ergebnis des Tests](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/86-rule-test.png)

3. Passt eine Regel nicht, wähle sie aus und klicke auf **Deaktivieren** oder **Bearbeiten**. **Regel löschen** entfernt sie ganz, deine Dateien bleiben dabei, wo sie sind.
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

1. Klicke auf **+ Neue Regel** und gib einen Namen ein, zum Beispiel „Rechnungen“ (1).
2. Wähle, was die Regel erfasst: **Dateiendungen**, **Ordner** oder **Alle übrigen Dateien** (2).
3. Bei Dateiendungen: Klicke auf eine Kategorie, zum Beispiel **Dokumente** (3), und dann auf die Endungen, zum Beispiel **.pdf** (4). Eine fehlende Endung tippst du unten ein und klickst auf **Hinzufügen**.
4. Wähle unter **Ziel-Panel** ein vorhandenes Panel (5). Oder lass **Neues Panel erstellen …** stehen und gib darunter einen Namen ein, dann entsteht es beim Sortieren.
5. Klicke auf **Regel speichern** (6).

![Eine eigene Regel anlegen](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/85-rule-editor.png)

Eigene Regeln haben Vorrang vor den mitgelieferten.

## Was auf dem Desktop bleibt

Ab der Version nach 2.3.100 bleiben diese Dinge immer liegen:

- Ordner, die ein Panel gerade anzeigt
- versteckte Dateien und Systemdateien
- unfertige Downloads, außer eine eigene Regel nennt ihre Endung

## Alles wieder zurück

Vor jedem Sortieren merkt sich das Programm, wo deine Dateien lagen. So holst du sie zurück: [[Backups]].
