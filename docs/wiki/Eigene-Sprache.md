# Eigene Sprache

[[English version|Your-own-language]]

Du kannst das ganze Programm in jede Sprache übersetzen. Dafür speichert es alle seine Texte in einer Datei, du übersetzt sie und holst sie zurück ins Programm.

## 1. Sprachdatei speichern

1. Klicke links auf **Allgemein** und dann auf **Sprachdatei exportieren …**.
2. Gib den Namen der Sprache ein, zum Beispiel `Français`.
3. Gib ein Kürzel ein, zum Beispiel `fr`. Die Kürzel `en`, `de` und `lv` sind schon vergeben. Möchtest du die deutschen Texte nur etwas ändern, nimm zum Beispiel `de-own`.
4. Wähle bei **Beginnen mit** leere Übersetzungen oder eine vorhandene Sprache als Vorlage.
5. Klicke auf **Exportieren** und wähle, wo die Datei liegen soll.

![Sprachdatei exportieren](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/98-export-language.png)

## 2. Übersetzen

1. Klicke mit der rechten Maustaste auf die Datei und wähle **Öffnen mit** und dann **Editor**.
2. Jede Zeile enthält links den englischen Text und rechts deine Übersetzung. Schreibe rechts zwischen die Anführungszeichen:

   ```
   "Back": "Retour",
   "Question {number} of {total}": "Question {number} sur {total}",
   ```

3. Speichere die Datei.

Darauf kommt es an:

- Der Text links bleibt, wie er ist.
- Wörter in geschweiften Klammern wie `{number}` ersetzt das Programm durch eine Zahl oder einen Namen. Sie müssen auch in deiner Übersetzung stehen, die Reihenfolge ist egal.
- Ein Anführungszeichen im Text schreibst du als `\"`, eine neue Zeile als `\n`.
- Du musst nicht alles auf einmal übersetzen. Was leer ist, erscheint auf Englisch.

## 3. Ins Programm holen

1. Klicke unter **Allgemein** auf **Sprachdatei importieren …** und wähle deine Datei.
2. Gibt es die Sprache schon, fragt das Programm, ob es sie ersetzen soll.
3. Danach siehst du, wie viele Texte übersetzt sind und wie viele Englisch bleiben. Die Sprache ist sofort eingestellt.

Meldet das Programm einen Fehler, nennt es die Zeile. Meistens fehlt dort oder in der Zeile davor ein Anführungszeichen oder ein Komma. Deine bisherige Sprache bleibt eingestellt.

## Später weitermachen

Wähle deine Sprache unter **Allgemein** aus und klicke wieder auf **Sprachdatei exportieren …**. Name, Kürzel und alle fertigen Übersetzungen sind schon eingetragen. Texte, die mit einer neuen Version dazugekommen sind, erkennst du an den leeren Anführungszeichen.

Die Datei enthält nur Texte des Programms, keine Einstellungen und keine Namen deiner Panels oder Ordner. Du kannst sie also ohne Bedenken weitergeben.
