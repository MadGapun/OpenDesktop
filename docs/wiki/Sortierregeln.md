# Sortierregeln

[[English version|Sort-rules]]

Sortierregeln räumen den Desktop auf. Bilder kommen zu Bildern, Dokumente zu Dokumenten.

> **Wichtig:** Dabei werden Dateien **wirklich verschoben**. Solange du nichts einschaltest und nicht auf **Jetzt sortieren** klickst, passiert nichts.

![Die Sortierregeln](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/de/04-sort-rules.png)

## Erst testen, dann sortieren

1. Klicke links auf **Sortierregeln**.
2. Klicke auf **Dateinamen testen …** und gib einen Namen ein, zum Beispiel `rechnung.pdf`. Klicke auf **Testen**. Das Programm zeigt, wohin die Datei käme. Verschoben wird nichts.

   ![Ergebnis des Tests](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/86-rule-test.png)

3. Passt eine Regel nicht, wähle sie aus und klicke auf **Deaktivieren** oder **Bearbeiten**. **Regel löschen** entfernt sie ganz, deine Dateien bleiben dabei, wo sie sind.
4. Klicke auf **Jetzt sortieren**.

Mit **Automatisch sortieren** werden auch neue Dateien auf dem Desktop laufend einsortiert. Eine Datei bleibt liegen, bis sie sich 30 Sekunden lang nicht verändert hat. So kannst du sie in Ruhe benennen.

## Die mitgelieferten Regeln

| Regel | Was sie erfasst |
|---|---|
| Ordner | Ordner |
| Bilder, Videos, Audio | Bilder, Videos, Musik |
| Dokumente | PDF, Word, Excel, PowerPoint, Text |
| Archive | ZIP und andere gepackte Dateien |
| Installer | Programme und Installationsdateien |
| Verknüpfungen | Verknüpfungen |
| Code | Programmdateien von Entwicklern |
| Sonstige | alles, wofür keine andere Regel passt |

Möchtest du Verknüpfungen auf dem Desktop behalten, schalte **Verknüpfungen** aus. Da **Sonstige** alles Übrige nimmt, schalte dann auch diese Regel aus.

Die neuen Panels und ihre Ordner heißen wie die Regeln, zum Beispiel **Bilder**. Hast du schon mit einer Version bis 2.3.104 sortiert, bleiben die englischen Namen, zum Beispiel **Images**.

## Eine eigene Regel

1. Klicke auf **+ Neue Regel** und gib einen Namen ein, zum Beispiel „Rechnungen“ (1).
2. Wähle, was die Regel erfasst: **Dateiendungen**, **Ordner** oder **Alle übrigen Dateien** (2).
3. Bei Dateiendungen: Klicke auf eine Kategorie, zum Beispiel **Dokumente** (3), und dann auf die Endungen, zum Beispiel **.pdf** (4). Eine fehlende Endung tippst du unten ein und klickst auf **Hinzufügen**.
4. Wähle unter **Ziel-Panel** ein vorhandenes Panel (5). Oder lass **Neues Panel erstellen …** stehen und gib darunter einen Namen ein, dann entsteht es beim Sortieren.
5. Klicke auf **Regel speichern** (6).

![Eine eigene Regel anlegen](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/85-rule-editor.png)

Eigene Regeln haben Vorrang vor den mitgelieferten.

## Was auf dem Desktop bleibt

Diese Dinge bleiben immer liegen:

- Ordner, die ein Panel gerade anzeigt
- versteckte Dateien und Systemdateien
- unfertige Downloads, außer eine eigene Regel nennt ihre Endung

## Wo die Dateien liegen

Sortierte Dateien liegen in einem Ordner auf deinem Computer. OneDrive sichert ihn nicht mit. So wählst du einen anderen:

1. Klicke unten auf **Speicherort …** und dann auf **Anderen Ordner wählen …**.
2. Wähle einen Ordner, der nicht auf dem Desktop liegt. Darin entsteht ein Unterordner **DesktopPlus**.
3. Bestätige die Frage mit **Ja**.

![Der Speicherort](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/87-storage.png)

Es wird nichts verschoben. Schon sortierte Dateien bleiben, wo sie sind, und stehen im Panel in einem eigenen Tab mit dem Zusatz „frühere Dateien“. **Standardordner verwenden** wechselt zurück.

## Alles wieder zurück

Vor jedem Sortieren merkt sich das Programm, wo deine Dateien lagen. So holst du sie zurück: [[Backups]].
