# Abweichungen vom Original

DesktopPlus stammt von [Koala280](https://github.com/Koala280/OpenDesktop) und steht unter der MIT-Lizenz. Diese Datei nennt alles, was in dieser Abwandlung anders ist.

**Grundlage:** DesktopPlus 2.3.0, Commit `eb56632`

## Was ist anders?

| Seit | Bereich | Was | Warum | Für das Original gedacht? |
|---|---|---|---|---|
| 2.3.100 | Updates | Neue Versionen kommen nur aus `MadGapun/OpenDesktop` | Sonst könnte eine Version die andere überschreiben | nein, nur hier |
| 2.3.100 | Versionsnummer | Die letzte Stelle beginnt bei 100 | Man sieht sofort, welche Fassung läuft | nein, nur hier |
| 2.3.100 | Sponsoring | Sponsor-Knopf und Kaffee-Link für diese Edition | Freiwillige Unterstützung, geht nicht an den Urheber des Originals | nein, nur hier |
| 2.3.100 | Veröffentlichung | Versionen entstehen als Entwurf, freigegeben wird von Hand | Erst ansehen, dann veröffentlichen | nein, nur hier |

An der Bedienung wurde bisher nichts geändert.

## Vorschläge an das Original

| Zweig | Was | Stand |
|---|---|---|
| `fix/updater-after-rename` | Der Updater akzeptiert Downloads auch unter dem Namen OpenDesktop. GitHub nennt sie seit der Umbenennung so, 2.3.0 lehnt sie ab | noch nicht eingereicht |

## Gut zu wissen

- Beide Fassungen benutzen **dieselben Einstellungen** (`%APPDATA%\DesktopPlus`) und laufen nicht gleichzeitig. Ein Wechsel in beide Richtungen ist möglich, solange sich das Format der Einstellungen nicht ändert.
- Das Installationsprogramm hat dieselbe Kennung wie das Original und ersetzt eine vorhandene Installation. Die ZIP-Fassung ersetzt nichts.
- Die Dateien sind nicht signiert. Windows kann beim ersten Start warnen.

## Zweige

- `master`: unveränderte Kopie des Originals
- `madgapun`: diese Abwandlung
- `fix/...`: einzelne Vorschläge, immer auf Grundlage des Originals

---

**In short:** This edition is based on DesktopPlus 2.3.0. It updates only from its own releases, uses version numbers from x.y.100 and creates releases as drafts. The user interface is unchanged. Both editions share the same settings.
