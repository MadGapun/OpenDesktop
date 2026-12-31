# Abweichungen vom Original

DesktopPlus stammt von [Koala280](https://github.com/Koala280/OpenDesktop) und steht unter der MIT-Lizenz. Diese Datei nennt alles, was in dieser Abwandlung anders ist.

**Grundlage:** DesktopPlus 2.3.0, Commit `eb56632`

## Was ist anders?

| Seit | Bereich | Was | Warum | Für das Original gedacht? |
|---|---|---|---|---|
| 2.3.100 | Name | Sichtbar heißt diese Fassung „DesktopPlus M“. Dateinamen und Speicherorte heißen weiter DesktopPlus | Man erkennt sofort, welche Fassung läuft, und Einstellungen und Updates funktionieren weiter | nein, nur hier |
| 2.3.100 | Wiederherstellung | Der Stand vor dem allerersten Sortieren bleibt immer erhalten | Das Original behält nur fünf Stände. Nach einigen Sortierläufen fehlt der Weg zurück für zuerst sortierte Dateien | ja, `fix/keep-first-sort-backup` |
| 2.3.100 | Panelgröße | Der zweite Doppelklick auf die Ecke passt immer die Höhe an | In der Symbolansicht des Originals korrigiert er manchmal nur die Breite um einen Bildpunkt | ja, noch ohne Zweig |
| 2.3.100 | Speichern | Ist die Einstellungsdatei kurz durch ein anderes Programm belegt, wird das Speichern bis zu einer Sekunde lang wiederholt | Das Original gibt sofort auf, zeigt einen Fehler und die letzte Änderung ist nicht gespeichert | ja, noch ohne Zweig |
| 2.3.100 | Symbole | Internet-Verknüpfungen (`.url`) zeigen immer das Symbol, das in ihnen eingetragen ist | Im Original fehlt es manchmal oder ist unscharf. Belegt durch einen Test, auch am Original | ja, noch ohne Zweig |
| 2.3.100 | Updates | Downloads werden auch unter dem Namen OpenDesktop akzeptiert | GitHub nennt sie seit der Umbenennung so, das Original lehnt sie ab | ja, `fix/updater-after-rename` |
| 2.3.100 | Updates | Neue Versionen kommen nur aus `MadGapun/OpenDesktop` | Sonst könnte eine Version die andere überschreiben | nein, nur hier |
| 2.3.100 | Versionsnummer | Die letzte Stelle beginnt bei 100 | Man sieht sofort, welche Fassung läuft | nein, nur hier |
| 2.3.100 | Sponsoring | Sponsor-Knopf und Kaffee-Link für DesktopPlus M | Freiwillige Unterstützung, geht nicht an den Urheber des Originals | nein, nur hier |
| 2.3.100 | Veröffentlichung | Versionen entstehen als Entwurf, freigegeben wird von Hand | Erst ansehen, dann veröffentlichen | nein, nur hier |
| 2.3.100 | Startseite und Doku | Startseite für Laien (EN, DE) mit Bildern, Technik in `docs/TECHNICAL.md` | Zuerst sehen, was das Programm tut | noch offen |
| 2.3.100 | Wiki | Anleitung für Laien, die Seiten liegen in `docs/wiki` und werden mit `wiki.yml` veröffentlicht. Jede Funktion hat eine Anleitung mit Bildern aus `docs/images/guide` | Schritt für Schritt auf Deutsch | noch offen |
| 2.3.100 | Prüfungen | Abläufe `verify.yml` und `screenshots.yml`, dazu `scripts/test-lifecycle.ps1`, `scripts/make-screenshots.ps1` und `scripts/make-guide-screenshots.ps1` | Echte Nutzung auf Wegwerfrechnern bei GitHub testen | noch offen |
| 2.3.100 | Hilfe | „Hilfe“ öffnet die Seite dieser Fassung, im deutschen Infobereich steht „DesktopPlus M öffnen“ | Fragen zu dieser Fassung sollen nicht beim Original landen | nein, nur hier |
| 2.3.101 | Sortieren | Ordner, die ein Panel anzeigt, werden nicht verschoben | Danach zeigte das Panel ins Leere | ja, noch ohne Zweig |
| 2.3.101 | Sortieren | Unfertige Downloads sowie versteckte Dateien und Systemdateien bleiben auf dem Desktop | Laufende Downloads wurden mitten im Laden verschoben | ja, noch ohne Zweig |
| 2.3.101 | Wiederherstellung | Nach dem Wiederherstellen ist das automatische Sortieren aus, mit Hinweis | Es räumte die zurückgeholten Dateien nach Sekunden wieder weg | ja, noch ohne Zweig |
| 2.3.101 | Wiederherstellung | Selbst angelegte Backups bleiben, bis man sie löscht. Sortieren ohne Wirkung legt keines an, ein gesperrtes altes verhindert kein neues | Wichtige Stände wurden verdrängt oder fehlten | ja, noch ohne Zweig |
| 2.3.101 | Kopieren | Kopieren und Verschieben läuft neben der Anzeige | Eine große Kopie hielt alle Panels an | ja, noch ohne Zweig |
| 2.3.101 | Laufwerke | Ordner auf Laufwerken, die später erscheinen, werden angezeigt und beobachtet | Das Panel blieb leer oder veraltet | ja, noch ohne Zweig |
| 2.3.101 | Suche | Viele Änderungen werden in einem Durchgang übernommen | Jede einzelne durchsuchte bisher das ganze Verzeichnis | ja, noch ohne Zweig |
| 2.3.101 | Dateibefehle | Kopieren ohne Auswahl lässt die Zwischenablage in Ruhe, reine Groß- und Kleinschreibung lässt sich ändern, Befehle ohne echten Ordner sind gesperrt | Kleine Fehler, durch Tests belegt | ja, noch ohne Zweig |
| 2.3.101 | Sprache | Der erste Start nutzt die Sprache von Windows, wenn das Programm sie enthält | Das Original startet immer auf Englisch | ja, noch ohne Zweig |
| 2.3.101 | Sortieren | Die Namen der mitgelieferten Regeln folgen der Sprache. Zielordner bleiben gleich | Sie waren immer englisch | ja, noch ohne Zweig |
| 2.3.101 | Einstellungen | Eine beschädigte Einstellungsdatei wird durch den letzten guten Stand ersetzt, mit Hinweis | Das Programm startete nicht mehr | ja, noch ohne Zweig |
| 2.3.101 | Einführung | Ohne Panels führt das Programm in drei Schritten zum ersten Panel. Überspringen geht, unter „Allgemein“ gibt es sie wieder | Neue Nutzer standen vor einer leeren Übersicht | ja, noch ohne Zweig |
| 2.3.101 | Assistent | Erklärt 15 Themen, stellt feste Fragen und richtet nach einer Zusammenfassung alles ein. Ohne KI, ohne Internet | Viele Funktionen fand man nur durch Ausprobieren | ja, noch ohne Zweig |
| 2.3.101 | Symbolansicht | Beide Zeilen eines Namens lassen sich ganz anklicken | Der untere Rand der zweiten Zeile reagierte nicht | ja, noch ohne Zweig |
| 2.3.101 | Große Ordner | Angaben zu Dateien werden zusammen mit dem Ordner gelesen | Das Original öffnet jede Datei noch einmal | ja, noch ohne Zweig |
| 2.3.101 | Updates | Reste alter Updates werden entfernt, das vorige Programm bleibt | Sie sammelten sich an | ja, noch ohne Zweig |
| 2.3.101 | Dateibefehle | Warnung vor endgültigem Löschen ohne Papierkorb, keine von Windows reservierten Ordnernamen | Vorsorge | ja, noch ohne Zweig |
| 2.3.101 | Suche | Eine Suche mit Text bleibt offen, bis man sie schließt | Die Treffer verschwanden auf dem Weg dorthin | ja, noch ohne Zweig |
| 2.3.101 | Bedienung | Fehlende Übersetzungen, Datum und Uhrzeit bei Backups, Layouts löschen, „Strg“ und „Umschalt“ in Tastenkürzeln | Beim Schreiben der Anleitungen gefunden | ja, noch ohne Zweig |
| 2.3.102 | Sortieren | Automatisches Sortieren wartet, bis sich ein neues Element 30 Sekunden nicht verändert hat | Es verschwand, während man noch den Namen tippte | ja, noch ohne Zweig |
| 2.3.102 | Beenden | Das Setup beendet ein laufendes Programm. Beim Abmelden und Herunterfahren wird vorher gespeichert | Das Setup brach ab, weil sich das Programm nur versteckte | ja, noch ohne Zweig |
| 2.3.102 | Laufwerke | Windows darf ein Laufwerk entfernen, das ein Panel zeigt. Gehen Änderungsmeldungen verloren, wird der Ordner neu gelesen | Das offene Panel hielt das Laufwerk fest | ja, noch ohne Zweig |
| 2.3.102 | Symbolansicht | Namen haben höchstens zwei Zeilen | Eine dritte Zeile ließ sich nicht anklicken | ja, noch ohne Zweig |
| 2.3.102 | Sortieren | Der Speicherort für sortierte Dateien ist wählbar | Der feste Ordner wird von OneDrive nicht gesichert | ja, noch ohne Zweig |
| 2.3.102 | Bildschirme | Panels haben für jede Monitor-Anordnung eigene Plätze | Nach dem Abdocken und Andocken lagen sie woanders | ja, noch ohne Zweig |
| 2.3.102 | Backups | Die Gründe in der Backup-Liste sind übersetzt | Sie blieben englisch | ja, noch ohne Zweig |
| 2.3.102 | Updates | Unter „Allgemein“ lässt sich eine andere veröffentlichte oder gesicherte Version installieren. Vor jedem Wechsel wird die laufende gesichert, die letzten drei bleiben | Zurück ging es nur von Hand | ja, noch ohne Zweig |
| 2.3.102 | Updates | Endet eine neue Version beim ersten Start mit einem Fehler, kommen die vorige und ihre Einstellungen zurück | Das Original bemerkt nur, wenn sich die Datei gar nicht starten lässt | ja, noch ohne Zweig |
| 2.3.102 | Bedienung | Das Hauptfenster öffnet passend zur Skalierung und nie größer als der freie Bildschirm | Auf kleinen Bildschirmen lag der untere Rand unter der Taskleiste | ja, noch ohne Zweig |
| 2.3.102 | Darstellung | Texte bleiben lesbar, wenn man von Glas auf deckend wechselt, und Bildlaufleisten passen zu hellen Farben | Auf hellen Panels verschwanden die Dateinamen | ja, noch ohne Zweig |
| 2.3.102 | Hilfe und Impressum | Eigene Seite mit Anleitung (auch mit F1), Version, Herausgeber, Original, Lizenz und Unterstützung | Es stand nirgends im Programm, von wem es ist | nur zum Teil, Links und Namen gehören zu dieser Fassung |
| 2.3.102 | Fehler melden | Öffnet ein vorbereitetes Formular bei GitHub, nur mit Programm- und Windows-Version. Meldungen gehen an diese Fassung | Es gab keinen Weg aus dem Programm heraus | nur zum Teil, Links gehören zu dieser Fassung |
| 2.3.103 | Bedienung | Vorgeschlagene Namen für neue Listen, Ordner, Layouts und Papierkorb-Panels sind übersetzt | Sie waren immer englisch | ja, noch ohne Zweig |
| 2.3.103 | Desktop | Was man vom Desktop in ein Panel zieht, verschwindet vom Desktop und kehrt beim Entfernen zurück. Mit `Strg` bleibt es wie im Original | Das Original kopiert oder verweist nur, der Desktop wird nicht leerer | ja, noch ohne Zweig |
| 2.3.103 | Angeheftete Listen | Ein umbenannter Eintrag bleibt in der Liste | Er verschwand aus der Liste | ja, noch ohne Zweig |
| 2.3.103 | Panels | Verknüpfungen stehen ohne `.lnk` und `.url` da, wie auf dem Desktop. Umbenennen behält die Endung | Aus „Editor“ wurde „Editor.lnk“ | ja, noch ohne Zweig |
| 2.3.103 | Darstellung | Jedes Panel kann ein eigenes Hintergrundbild haben: Ausschnitt, gestreckt oder gekachelt, mit Regler zum Abdunkeln. Ältere Versionen behalten die Einstellung und zeigen die Farbe | Panels auf einen Blick unterscheiden | ja, noch ohne Zweig |
| 2.3.104 | Assistent | Neues Thema „Desktop-Symbole aufräumen“: verteilt die Symbole nach Vorschlag auf Panels wie „Programme“ und „Spiele“ | Das ging nur durch Ziehen, und der Assistent erklärte es nicht | ja, noch ohne Zweig |
| 2.3.104 | Desktop | Windows fragt für mehrere Symbole aller Benutzer nur einmal nach Erlaubnis | Es fragte für jedes einzeln | ja, noch ohne Zweig |
| 2.3.105 | Sortieren | Panels und Ordner der mitgelieferten Regeln heißen in der gewählten Sprache. Schon benutzte Namen bleiben | Auf Deutsch entstanden Panels wie „Images“ | ja, noch ohne Zweig |
| 2.3.106 | Darstellung | Farbpalette, Designvorlage oder anderes Panel mit der Maus wählen beendet das Programm nicht mehr | Das Programm schloss sich dabei manchmal ohne Meldung | ja, `fix/design-studio-choices` |
| 2.3.106 | Darstellung | Auswahllisten bleiben beim ersten Klick offen | Sie schlossen sich sofort und brauchten einen zweiten Klick | ja, `fix/design-studio-choices` |
| 2.3.107 | Panels | Ein eingeklapptes Panel mit „Bei Mausberührung aufklappen“ öffnet sich auch, wenn man etwas vom Desktop oder aus einem anderen Programm darüber zieht | Es blieb zu, das Symbol landete daneben | ja, noch ohne Zweig |
| 2.3.107 | Panels | Der erste Doppelklick auf den Kopf schließt ein Panel, das beim Einschalten von „Bei Mausberührung aufklappen“ schon offen war | Der erste Doppelklick blieb ohne Wirkung | ja, noch ohne Zweig |
| 2.3.107 | Panels | „Höhe an Inhalt anpassen“ zeigt in der Listenansicht alle Zeilen | Das Panel wurde zu niedrig | ja, noch ohne Zweig |
| 2.3.107 | Panels | Ein nicht erreichbarer Ordner wird in der gewählten Sprache gemeldet | Das Panel behauptete, der Ordner sei leer | ja, noch ohne Zweig |
| 2.3.107 | Panels | Neue Panels werden sofort gezeichnet, „Loading…“ ist übersetzt | Sie blieben nach dem Sortieren kurz schwarz | ja, noch ohne Zweig |
| 2.3.107 | Darstellung | Ohne die Transparenzeffekte von Windows behält mattes Glas seine Farbe, und die Seite „Glas“ weist darauf hin | Es wurde schwarz oder grau | ja, noch ohne Zweig |
| 2.3.107 | Darstellung | Die Felder erscheinen nach einer Auswahl erst, wenn alle an ihrem Platz sind | Man sah kurz ein halb aufgebautes Formular | ja, noch ohne Zweig |
| 2.3.107 | Tastenkürzel | Die Tasten heißen wie in der gewählten Sprache, gespeichert wird wie im Original | Auf Deutsch stand dort „Ctrl“ | ja, noch ohne Zweig |
| 2.3.107 | Sortieren | „Dateinamen testen“ hat den Knopf „Testen“ und ein Beispiel in der gewählten Sprache. Sicherungen davor heißen „Vor dem Sortieren“ | Der Knopf hieß „Speichern“, das Beispiel war englisch, die Sicherung hieß „Vor Auto-Sort“ | ja, noch ohne Zweig |
| 2.3.108 | Speichern | Einstellungen werden neben der Anzeige gespeichert | Eine ausgelastete Festplatte hielt alle Fenster an, gemessen bis zu 6,5 Sekunden | ja, noch ohne Zweig |
| 2.3.110 | Panels | „Panels ausrichten“ ordnet alle Panels in einem einstellbaren Raster an und hält es auf Wunsch | Jedes Panel musste einzeln eingeklappt, auf gleiche Breite gezogen und verschoben werden | ja, noch ohne Zweig |
| 2.3.110 | Panels | Ein gezogenes Panel rastet am Bildschirmrand und an anderen Panels ein, mit Alt bleibt es frei | Panels ließen sich nur nach Augenmaß aneinanderlegen | ja, noch ohne Zweig |
| 2.3.110 | Panels | Untereinander eingerastete Panels rutschen nach unten, wenn man das obere mit einem Klick öffnet, und kehren beim Einklappen zurück. Je Panel abschaltbar | Das offene Panel verdeckte die darunter | ja, noch ohne Zweig |
| 2.3.110 | Panels | Ein Panel liegt vor den anderen, sobald es sich öffnet | Es lag hinter einem Nachbarn, bis man es anklickte | ja, noch ohne Zweig |
| 2.3.110 | Panels | Mit „Bei Mausberührung aufklappen“ hält ein Klick auf den Kopf das Panel offen und vorne, der nächste schließt es. Ein anderes Panel löst es ab, mit Strg bleiben beide offen. Ein Doppelklick auf den leeren Desktop schließt alle, nach einem Neustart sind sie zu | Beim Weg über den Desktop verdeckten andere Panels das, mit dem man arbeitete, und Schließen brauchte einen Doppelklick | ja, noch ohne Zweig |
| 2.3.110 | Panels | Ein Panel, das beim Öffnen am unteren Rand nach oben rückt, kehrt beim Einklappen an seinen Platz zurück | Es blieb am unteren Rand liegen | ja, noch ohne Zweig |
| 2.3.110 | Sprachen | „Sprachdatei exportieren“ schreibt alle Texte in eine Datei, die man übersetzen und wieder importieren kann, auch den Assistenten | Eigene Sprachen konnten nur einen kleinen Teil der Texte übersetzen, und es gab keine Vorlage | ja, noch ohne Zweig |
| 2.3.110 | Sprachen | Fehlermeldungen sind übersetzt | Viele erschienen nur auf Englisch | ja, noch ohne Zweig |
| 2.3.111 | Layouts | `Strg + Alt + L` schaltet zum nächsten Layout, jedes Layout kann eigene Tasten bekommen | Zum Umschalten musste man das Programm öffnen | ja, noch ohne Zweig |
| 2.3.111 | Layouts | Verknüpfungen für Layouts auf dem Desktop, auch wenn das Programm nicht läuft. Das Sortieren lässt sie liegen | Umschalten mit einem Doppelklick | ja, noch ohne Zweig |
| 2.3.111 | Layouts | Beim Umschalten behält das bisherige Layout seine Änderungen, seine Elemente vom Desktop und seine Plätze je Monitor-Anordnung | Änderungen gingen verloren, und die Elemente landeten wieder auf dem Desktop | ja, noch ohne Zweig |
| 2.3.112 | Panels | Auch im Raster ausgerichtete Panels rutschen nach unten, wenn man das obere mit einem Klick öffnet, und kehren danach auf ihren Platz zurück | Im Raster verdeckte das offene Panel die darunter | ja, noch ohne Zweig |
| 2.3.113 | Panels | Kurz `Strg + Alt + F` drücken lässt die Panels vor allen Fenstern, bis man noch einmal drückt oder in ein anderes Fenster klickt. Der Befehl steht auch im Menü neben der Uhr | Man musste die Tasten die ganze Zeit halten | ja, noch ohne Zweig |
| 2.3.113 | Tastenkürzel | Unter jedem Feld steht, was die Tasten bewirken | Man musste es in der Anleitung nachlesen | ja, noch ohne Zweig |

Alles andere wird bedient wie im Original.

## Für das Original

Diese Datei informiert, was hier geändert wurde. Koala280 kann davon übernehmen, was passt, und muss nichts davon. Drei Korrekturen liegen fertig getrennt vor, jede auf Grundlage des Originals und mit eigenem Test:

| Zweig | Was | Ansehen |
|---|---|---|
| `fix/updater-after-rename` | Der Updater akzeptiert Downloads auch unter dem Namen OpenDesktop | [Änderung](https://github.com/MadGapun/OpenDesktop/compare/master...fix/updater-after-rename) |
| `fix/keep-first-sort-backup` | Der Stand vor dem ersten Sortieren wird nie gelöscht | [Änderung](https://github.com/MadGapun/OpenDesktop/compare/master...fix/keep-first-sort-backup) |
| `fix/design-studio-choices` | Das Design-Studio beendet das Programm nicht mehr, Auswahllisten bleiben beim ersten Klick offen | [Änderung](https://github.com/MadGapun/OpenDesktop/compare/master...fix/design-studio-choices) |

## Gut zu wissen

- Beide Fassungen benutzen **dieselben Einstellungen** (`%APPDATA%\DesktopPlus`) und laufen nicht gleichzeitig. Ein Wechsel in beide Richtungen ist möglich, solange sich das Format der Einstellungen nicht ändert.
- Das Installationsprogramm hat dieselbe Kennung wie das Original und ersetzt eine vorhandene Installation. Die ZIP-Fassung ersetzt nichts.
- Die Dateien sind nicht signiert. Windows kann beim ersten Start warnen.

## Zweige

- `master`: unveränderte Kopie des Originals
- `madgapun`: diese Abwandlung
- `fix/...`: einzelne Korrekturen für das Original, immer auf dessen Grundlage

---

**In short:** DesktopPlus M is based on DesktopPlus 2.3.0. It always keeps the restore point from before the first sort and always shows the own icon of internet shortcuts and saves settings even while another program briefly reads them, and fits icon panels reliably. It updates only from its own releases, uses version numbers from x.y.100 and creates releases as drafts. Since 2.3.101 it leads new users to their first panel, offers an optional assistant, sorts more carefully, makes restoring last, keeps panels responsive during copies and picks up drives that appear later. Since 2.3.102 it can go back to an earlier version, stores sorted files where you choose, keeps panel positions for each monitor setup, and has a help page with problem reports. Since 2.3.103 icons leave the desktop when dragged into a panel, and panels can have background pictures. Since 2.3.104 the assistant sorts desktop icons into panels. Since 2.3.105 the panels of the included sort rules have names in the selected language. Since 2.3.106 choosing a palette no longer closes the program, and lists under Appearance stay open at the first click. Since 2.3.107 collapsed panels that expand on hover also open while something is dragged over them, and glass keeps its color without the transparency effects of Windows. Since 2.3.108 the settings are saved without holding up the windows. Since 2.3.110 all panels can be arranged in a grid, dragged panels snap to the screen and to each other, snapped panels make room when the one above opens, panels that expand on hover are kept open and folded with a click on the title, and a language file with every text can be exported, translated and imported. Since 2.3.111 layouts can be switched with keys and with shortcuts on the desktop, and each keeps its changes. Since 2.3.112 panels in a grid make room for an open panel, too. Everything else works as before. Both editions share the same settings.
