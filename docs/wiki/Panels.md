# Panels anlegen und anordnen

[[English version|Arranging-panels]]

Dein allererstes Panel legst du mit [[dieser Anleitung|Erste-Schritte]] an. Hier steht alles Weitere.

![Die Teile eines Panels](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/20-panel-parts.png)

1. **Pfeil:** zum übergeordneten Ordner
2. **Kopfzeile:** ziehen verschiebt das Panel, ein Doppelklick klappt es ein
3. **Strich:** einklappen, wird dann zum Plus zum Ausklappen
4. **X:** ausblenden, gelöscht wird dabei nichts
5. **Ecke:** ziehen ändert die Größe

## Eine angeheftete Liste anlegen

Sie sammelt Dateien, Ordner und Programme von überall. Die Originale bleiben, wo sie sind. Nur was vom Desktop kommt, [[verschwindet dort|Desktop-aufräumen]].

1. Klicke in der **Übersicht** auf **Angeheftete Liste**.
2. Gib einen Namen ein und klicke auf **Speichern**.
3. Ziehe Dateien, Ordner oder Programme aus dem Windows-Explorer in das neue Panel.

![Name der angehefteten Liste](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/21-pinned-name.png)

Einen Eintrag nimmst du wieder heraus, indem du ihn anklickst und `Entf` drückst. Das Original bleibt erhalten. Was vom Desktop kam, liegt danach wieder dort.

## Den Papierkorb als Panel anlegen

1. Klicke in der **Übersicht** mit der rechten Maustaste in die Liste der Panels.
2. Wähle **Neues Papierkorb-Panel**.

![Rechtsklick in der Übersicht](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/22-overview-menu.png)

Was du in dieses Panel ziehst, landet im Papierkorb. Mit einem Rechtsklick auf eine Datei öffnest du das Windows-Menü, um sie wiederherzustellen.

## Panels im Raster ausrichten

Mit einem Klick stehen alle sichtbaren Panels gleich breit und mit gleichem Abstand in Spalten.

1. Klicke in der **Übersicht** neben **Deine Panels** auf **Panels ausrichten**.
2. Stelle ein, wie das Raster aussehen soll. Für den Anfang passen die vorgeschlagenen Werte.
3. Klicke auf **Ausrichten**. Die Seite bleibt offen, du kannst also gleich andere Werte ausprobieren.

![Die Seite Panels ausrichten](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/26-arrange.png)

| Feld | Wirkung |
|---|---|
| Alle Panels einklappen | nur die Titel bleiben zu sehen, sonst behalten offene Panels ihre Höhe |
| Abstand in Pixeln | Lücke zwischen den Panels und zum Rand, bei 0 liegen sie direkt aneinander |
| Breite der Panels in Pixeln | gilt für alle Panels |
| Anzahl der Spalten | **So viele wie nötig** beginnt eine neue Spalte, wenn eine voll ist |
| Reihenfolge | die Panels stehen untereinander oder nebeneinander |
| Startecke | in dieser Ecke des Bildschirms beginnt das Raster |
| Raster beibehalten | neue Panels reihen sich ein, andere rücken nach |

![Ausgerichtete Panels auf dem Desktop](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/27-arranged.png)

Bei **Raster beibehalten** ziehst du ein Panel einfach an eine andere Stelle. Es nimmt den nächsten Platz ein, die anderen rücken nach.

Öffnest du ein Panel mit einem Klick, rutschen die unteren in seiner Spalte nach unten. Klappst du es ein, kehren sie auf ihren Platz zurück. Ist unten kein Platz mehr, werden sie überdeckt.

Gefällt dir das Ergebnis nicht, klicke auf derselben Seite auf **Plätze von vorher zurückholen**.

Gut zu wissen:

- Jedes Panel bleibt auf seinem Bildschirm.
- Auch Panels mit gesperrter Position werden ausgerichtet. Die Sperre schützt nur vor dem Verschieben mit der Maus.
- Schneller geht es mit einem Rechtsklick auf das Symbol neben der Uhr und **Panels ausrichten**. Dann gelten die gespeicherten Werte.

## Panels aneinander einrasten

Ziehst du ein Panel nah an den Bildschirmrand oder an ein anderes Panel, springt es genau an die Kante. Halte beim Ziehen `Alt` gedrückt, wenn es frei liegen soll. Solange du das Raster beibehältst, gilt das Raster.

Liegen Panels so direkt untereinander, machen sie einander Platz: Öffnest du das obere mit einem Klick, rutschen die unteren nach unten. Klappst du es ein, kehren sie zurück. Ist unten kein Platz mehr, werden sie wie bisher überdeckt.

Soll ein Panel die unteren immer überdecken, stelle in seinen [[Panel-Einstellungen]] unter **Verhalten** bei **Eingerastete Panels darunter** ein: **Werden beim Öffnen überdeckt**.

## Mehrere Bildschirme

Das Programm merkt sich den Platz deiner Panels für jede Anordnung von Bildschirmen. Steckst du den Laptop wieder an, liegen sie dort, wo sie waren.

## Größe an den Inhalt anpassen

1. Doppelklicke auf die Ecke unten rechts. Die Breite passt sich an.
2. Doppelklicke noch einmal. Jetzt passt sich die Höhe an.

## Einklappen

Klicke auf den Strich oben rechts oder doppelklicke auf die Kopfzeile. Es bleibt nur die Kopfzeile stehen. Genauso klappst du das Panel wieder aus.

![Ein eingeklapptes Panel](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/23-collapsed.png)

## Mit der Maus aufklappen und offen halten

Ein eingeklapptes Panel kann sich von selbst öffnen, sobald die Maus darüber steht. Schalte dafür **Bei Mausberührung aufklappen** ein. Das steht in den [[Panel-Einstellungen]] unter **Verhalten**.

| Das machst du | Das passiert |
|---|---|
| mit der Maus darüberfahren | das Panel öffnet sich vor den anderen und schließt sich, wenn du es verlässt |
| auf die Kopfzeile klicken | es bleibt offen und vorne, auch wenn du über andere Panels fährst |
| noch einmal auf die Kopfzeile klicken | es schließt sich |
| auf die Kopfzeile eines anderen Panels klicken | das andere bleibt offen, das erste schließt sich |
| `Strg` halten und auf die Kopfzeile klicken | beide bleiben offen, zum Beispiel um Dateien hinüberzuziehen |
| doppelt auf den leeren Desktop klicken | alle angeklickten Panels schließen sich |

Ein Klick auf Dateien, auf den Desktop oder in ein anderes Programm schließt nichts. Nach einem Neustart sind diese Panels wieder eingeklappt.

Den Doppelklick auf den Desktop schaltest du unter [[Allgemein]] mit **Doppelklick auf den leeren Desktop klappt offene Panels ein** aus.

## Aus- und wieder einblenden

1. Öffne die **Übersicht**.
2. Klicke in der Zeile des Panels auf den Schalter unter **Sichtbar**.

![Schalter in der Übersicht](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/24-visibility.png)

Für mehrere Panels auf einmal hältst du `Strg` gedrückt, klickst die Zeilen an und dann auf **Einblenden** oder **Ausblenden**. **Panels umschalten** in der linken Leiste blendet alle zusammen aus und wieder ein.

## Gegen Verschieben sperren

1. Klicke mit der rechten Maustaste in das Panel und wähle **Panel-Einstellungen**.
2. Klicke auf **Verhalten**.
3. Wähle bei **Panel verschieben** den Eintrag **Position und Größe sperren**.
4. Klicke auf **Speichern**.

## Ein Panel entfernen

1. Klicke in der **Übersicht** mit der rechten Maustaste auf das Panel.
2. Wähle **Panel entfernen**. Es verschwindet sofort, ohne Rückfrage.

Der Ordner und alle Dateien bleiben erhalten. Vorher legt das Programm ein [[Backup|Backups]] an, mit dem du das Panel zurückholen kannst.
