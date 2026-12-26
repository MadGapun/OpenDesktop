use serde_json::Value;
use std::{cell::RefCell, collections::HashMap, path::Path, sync::OnceLock};

mod arrange;
mod guides;

fn bundled() -> &'static Value {
    static BUNDLED: OnceLock<Value> = OnceLock::new();
    BUNDLED.get_or_init(|| {
        serde_json::from_str(include_str!("../assets/languages.json"))
            .expect("Bundled languages are valid")
    })
}
thread_local! { static CURRENT: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new()); }
pub fn configure(code: &str, directory: &Path) {
    let english = bundled()["en"].as_object().unwrap();
    let mut translations = bundled()
        .get(code)
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for folder in [
        crate::config::app_data().join("DesktopPlus/Languages"),
        directory.to_owned(),
    ] {
        if let Ok(files) = std::fs::read_dir(folder) {
            for file in files
                .filter_map(Result::ok)
                .filter(|file| file.path().extension().is_some_and(|ext| ext == "json"))
            {
                if let Ok((language, _, values)) = read(&file.path()) {
                    if language == code {
                        translations.extend(values);
                    }
                }
            }
        }
    }
    let mut phrases = HashMap::new();
    for (key, source) in english {
        if let (Some(source), Some(target)) = (
            source.as_str(),
            translations.get(key).and_then(Value::as_str),
        ) {
            phrases.insert(source.to_owned(), target.to_owned());
        }
    }
    if matches!(code, "de" | "lv") {
        for (source, german, latvian) in [
            (
                "Updates are disabled in test and debug builds.",
                "Updates sind in Test- und Debug-Versionen deaktiviert.",
                "Atjauninājumi testa un atkļūdošanas versijās ir atspējoti.",
            ),
            (
                "Checking for updates and preparing the download…",
                "Updates werden gesucht und heruntergeladen …",
                "Tiek meklēti un lejupielādēti atjauninājumi…",
            ),
            (
                "DesktopPlus is up to date.",
                "DesktopPlus ist aktuell.",
                "DesktopPlus ir atjaunināts.",
            ),
            (
                "Version {version} is ready. Install now and restart DesktopPlus?",
                "Version {version} ist bereit. Jetzt installieren und DesktopPlus neu starten?",
                "Versija {version} ir gatava. Instalēt un restartēt DesktopPlus?",
            ),
            (
                "Version {version} will be installed at the next start.",
                "Version {version} wird beim nächsten Start installiert.",
                "Versija {version} tiks instalēta nākamajā palaišanas reizē.",
            ),
            (
                "Update installation cancelled.",
                "Update-Installation abgebrochen.",
                "Atjauninājuma instalēšana atcelta.",
            ),
            (
                "Update failed:",
                "Update fehlgeschlagen:",
                "Atjaunināšana neizdevās:",
            ),
            (
                "Use another version…",
                "Andere Version verwenden …",
                "Izmantot citu versiju…",
            ),
            (
                "Use another version",
                "Andere Version verwenden",
                "Izmantot citu versiju",
            ),
            ("Version", "Version", "Versija"),
            ("Install", "Installieren", "Instalēt"),
            (
                "{version} (saved on this computer)",
                "{version} (auf diesem Rechner gesichert)",
                "{version} (saglabāta šajā datorā)",
            ),
            (
                "{version} (download from GitHub)",
                "{version} (von GitHub laden)",
                "{version} (lejupielādēt no GitHub)",
            ),
            (
                "Installed: {version}. Your settings are kept.",
                "Installiert: {version}. Deine Einstellungen bleiben erhalten.",
                "Instalēta: {version}. Iestatījumi tiek saglabāti.",
            ),
            (
                "Installed: {version}. GitHub cannot be reached, only saved versions are shown.",
                "Installiert: {version}. GitHub ist nicht erreichbar, nur gesicherte Versionen.",
                "Instalēta: {version}. GitHub nav sasniedzams, tikai saglabātās versijas.",
            ),
            (
                "Install version {version} and restart DesktopPlus?",
                "Version {version} installieren und DesktopPlus neu starten?",
                "Instalēt versiju {version} un restartēt DesktopPlus?",
            ),
            (
                "Automatic updates will be switched off so that this version stays. You can switch them on again under General.",
                "Automatische Updates werden dabei ausgeschaltet, damit diese Version bleibt. Unter „Allgemein“ kannst du sie wieder einschalten.",
                "Automātiskie atjauninājumi tiks izslēgti, lai šī versija paliktu. Tos var atkal ieslēgt sadaļā “Vispārīgi”.",
            ),
            (
                "There is no other version yet.",
                "Es gibt noch keine andere Version.",
                "Citas versijas vēl nav.",
            ),
            (
                "The versions could not be loaded from GitHub:",
                "Die Versionen konnten nicht von GitHub geladen werden:",
                "Versijas neizdevās ielādēt no GitHub:",
            ),
            (
                "Version {version} did not start. The previous version and its settings were restored.",
                "Version {version} ließ sich nicht starten. Die vorige Version und ihre Einstellungen sind wieder da.",
                "Versija {version} nepalaidās. Iepriekšējā versija un tās iestatījumi ir atjaunoti.",
            ),
            (
                "Automatic sorting is now off so that restored files stay on the desktop. You can switch it on again under Sort rules.",
                "Das automatische Sortieren ist jetzt aus, damit die wiederhergestellten Dateien auf dem Desktop bleiben. Unter „Sortierregeln“ kannst du es wieder einschalten.",
                "Automātiskā kārtošana tagad ir izslēgta, lai atjaunotie faili paliktu uz darbvirsmas. To var atkal ieslēgt kārtošanas kārtulās.",
            ),
            (
                "The settings file was damaged. The last good state was loaded instead. Newer changes may be missing. The damaged file was kept as:",
                "Die Einstellungsdatei war beschädigt. Stattdessen wurde der letzte gute Stand geladen. Neuere Änderungen können fehlen. Die beschädigte Datei liegt noch hier:",
                "Iestatījumu fails bija bojāts. Tā vietā ielādēts pēdējais labais stāvoklis. Var trūkt jaunāku izmaiņu. Bojātais fails saglabāts šeit:",
            ),
            (
                "The settings file was damaged and no earlier state was found. The program starts with default settings. The damaged file was kept as:",
                "Die Einstellungsdatei war beschädigt und es gibt keinen früheren Stand. Das Programm startet mit Standardeinstellungen. Die beschädigte Datei liegt noch hier:",
                "Iestatījumu fails bija bojāts, un agrāks stāvoklis nav atrasts. Programma sākas ar noklusējuma iestatījumiem. Bojātais fails saglabāts šeit:",
            ),
            ("Other", "Sonstige", "Citi"),
            ("Rule: Shortcuts", "Verknüpfungen", "Īsceļi"),
            ("Storage location…", "Speicherort …", "Glabāšanas vieta…"),
            ("Open {folder}", "{folder} öffnen", "Atvērt {folder}"),
            ("Choose another folder…", "Anderen Ordner wählen …", "Izvēlēties citu mapi…"),
            ("Use the standard folder", "Standardordner verwenden", "Izmantot standarta mapi"),
            ("earlier files", "frühere Dateien", "agrākie faili"),
            ("Before changing the storage location", "Vor dem Ändern des Speicherorts", "Pirms glabāšanas vietas maiņas"),
            ("Choose a folder outside the desktop.", "Bitte einen Ordner außerhalb des Desktops wählen.", "Izvēlieties mapi ārpus darbvirsmas."),
            ("New files will be sorted into this folder:\n{folder}\n\nNothing is moved. Files sorted before stay where they are, and their panels get another tab for them. Continue?", "Neue Dateien werden künftig in diesen Ordner sortiert:\n{folder}\n\nEs wird nichts verschoben. Schon sortierte Dateien bleiben, wo sie sind, und ihre Panels bekommen dafür einen weiteren Tab. Fortfahren?", "Jauni faili turpmāk tiks kārtoti šajā mapē:\n{folder}\n\nNekas netiek pārvietots. Jau sakārtotie faili paliek savās vietās, un to paneļi iegūst vēl vienu cilni. Vai turpināt?"),
            ("Where are the files stored?", "Wo liegen die Dateien?", "Kur glabājas faili?"),
            ("Sorted files are stored in a folder on this computer. OneDrive does not back it up, even if it backs up your desktop. Choose another folder with Storage location, for example in OneDrive. Files sorted before stay where they are.", "Sortierte Dateien liegen in einem Ordner auf diesem Computer. OneDrive sichert ihn nicht, auch wenn dein Desktop gesichert wird. Unter „Speicherort“ wählst du einen anderen Ordner, zum Beispiel in OneDrive. Schon sortierte Dateien bleiben, wo sie sind.", "Sakārtotie faili glabājas mapē šajā datorā. OneDrive to nedublē, pat ja dublē darbvirsmu. Ar “Glabāšanas vieta” izvēlies citu mapi, piemēram, OneDrive. Jau sakārtotie faili paliek savās vietās."),
            ("Details", "Details", "Detaļas"),
            ("Icons", "Symbole", "Ikonas"),
            ("Photos", "Fotos", "Fotoattēli"),
            ("Rename item", "Element umbenennen", "Pārdēvēt vienumu"),
            ("Folder name", "Ordnername", "Mapes nosaukums"),
            ("Save layout", "Layout speichern", "Saglabāt izkārtojumu"),
            ("My layout", "Mein Layout", "Mans izkārtojums"),
            ("Delete a layout…", "Layout löschen …", "Dzēst izkārtojumu…"),
            (
                "Delete the saved layout \"{name}\"? Your panels and files stay as they are.",
                "Gespeichertes Layout „{name}“ löschen? Deine Panels und Dateien bleiben, wie sie sind.",
                "Vai dzēst saglabāto izkārtojumu “{name}”? Paneļi un faili netiks mainīti.",
            ),
            ("Backup", "Backup", "Dublējums"),
            (
                "Unreadable backup",
                "Nicht lesbares Backup",
                "Nelasāms dublējums",
            ),
            (
                "Creating backup",
                "Backup wird erstellt",
                "Tiek veidots dublējums",
            ),
            (
                "Loading backups",
                "Backups werden geladen",
                "Tiek ielādēti dublējumi",
            ),
            (
                "Restoring backup",
                "Backup wird wiederhergestellt",
                "Tiek atjaunots dublējums",
            ),
            (
                "Deleting backup",
                "Backup wird gelöscht",
                "Tiek dzēsts dublējums",
            ),
            ("Please wait…", "Bitte warten …", "Lūdzu, uzgaidiet…"),
            (
                "Restore this layout and its recorded file moves? A safety backup will be created first.",
                "Diesen Stand wiederherstellen und die aufgezeichneten Dateien zurücklegen? Vorher wird ein Sicherheits-Backup angelegt.",
                "Vai atjaunot šo stāvokli un reģistrētās failu pārvietošanas? Vispirms tiks izveidots drošības dublējums.",
            ),
            (
                "Delete this backup? Your files will not be deleted.",
                "Dieses Backup löschen? Deine Dateien werden nicht gelöscht.",
                "Vai dzēst šo dublējumu? Jūsu faili netiks dzēsti.",
            ),
            (
                "Before restore",
                "Vor dem Wiederherstellen",
                "Pirms atjaunošanas",
            ),
            (
                "Before removing panel",
                "Vor dem Entfernen eines Panels",
                "Pirms paneļa noņemšanas",
            ),
            (
                "Before changing tabs",
                "Vor dem Ändern der Tabs",
                "Pirms ciļņu maiņas",
            ),
            (
                "Before applying layout",
                "Vor dem Laden eines Layouts",
                "Pirms izkārtojuma lietošanas",
            ),
            (
                "Before uninstall restore",
                "Vor dem Wiederherstellen bei der Deinstallation",
                "Pirms atjaunošanas atinstalējot",
            ),
            (
                "Restore before uninstall",
                "Vor der Deinstallation wiederherstellen",
                "Atjaunot pirms atinstalēšanas",
            ),
            (
                "Imported backup",
                "Importiertes Backup",
                "Importēts dublējums",
            ),
            (
                "Sorting desktop…",
                "Desktop wird sortiert …",
                "Tiek kārtota darbvirsma…",
            ),
            (
                "Sorted {count} items; saved {duplicates} duplicate shortcuts; {errors} errors.",
                "{count} Elemente sortiert, {duplicates} doppelte Verknüpfungen gesichert, {errors} Fehler.",
                "Sakārtoti {count} vienumi; saglabāti {duplicates} dublēti īsceļi; {errors} kļūdas.",
            ),
            (
                "Shortcut already in use: {value}",
                "Tastenkürzel wird schon verwendet: {value}",
                "Īsinājumtaustiņš jau tiek izmantots: {value}",
            ),
            (
                "Invalid shortcut: {value}",
                "Ungültiges Tastenkürzel: {value}",
                "Nederīgs īsinājumtaustiņš: {value}",
            ),
            (
                "Enter a valid folder name.",
                "Bitte einen gültigen Ordnernamen eingeben.",
                "Ievadiet derīgu mapes nosaukumu.",
            ),
            (
                "Enter a valid filename.",
                "Bitte einen gültigen Dateinamen eingeben.",
                "Ievadiet derīgu faila nosaukumu.",
            ),
            (
                "An item with that name already exists.",
                "Ein Element mit diesem Namen gibt es schon.",
                "Vienums ar šādu nosaukumu jau pastāv.",
            ),
            ("Appearance", "Darstellung", "Izskats"),
            ("Design studio", "Design-Studio", "Dizaina studija"),
            (
                "Your panels. Your style. Every detail.",
                "Deine Panels. Dein Stil. Bis ins Detail.",
                "Tavi paneļi. Tavs stils. Katra detaļa.",
            ),
            ("Global design", "Globales Design", "Kopējais dizains"),
            ("Customize", "Anpassen", "Pielāgot"),
            ("Color palette", "Farbpalette", "Krāsu palete"),
            (
                "Choose a palette…",
                "Farbvorlage auswählen …",
                "Izvēlēties paleti…",
            ),
            ("Midnight", "Mitternacht", "Pusnakts"),
            ("Daylight", "Tageslicht", "Dienasgaisma"),
            ("Graphite", "Graphit", "Grafīts"),
            ("Forest", "Wald", "Mežs"),
            ("Rose", "Rosé", "Roze"),
            ("Pick color", "Farbe wählen", "Izvēlēties krāsu"),
            ("Choose…", "Wählen …", "Izvēlēties…"),
            ("Inherited", "Geerbt", "Mantots"),
            ("Buttons", "Schaltflächen", "Pogas"),
            ("Save design", "Design speichern", "Saglabāt dizainu"),
            ("Undo changes", "Zurücksetzen", "Atsaukt izmaiņas"),
            (
                "Preview on desktop",
                "Desktop-Vorschau",
                "Priekšskatījums darbvirsmā",
            ),
            (
                "Preview state",
                "Vorschauzustand",
                "Priekšskatījuma stāvoklis",
            ),
            ("Expanded", "Ausgeklappt", "Izvērsts"),
            ("With tabs", "Mit Tabs", "Ar cilnēm"),
            ("Collapsed", "Eingeklappt", "Sakļauts"),
            (
                "LIVE PREVIEW",
                "LIVE-VORSCHAU",
                "TIEŠRAIDES PRIEKŠSKATĪJUMS",
            ),
            (
                "Sample files. View glass on your desktop.",
                "Beispieldateien. Glaseffekte siehst du in der Desktop-Vorschau.",
                "Parauga faili. Skatiet stikla efektus darbvirsmā.",
            ),
            (
                "Unsaved changes · preview only",
                "Ungespeicherte Änderungen · nur Vorschau",
                "Nesaglabātas izmaiņas · tikai priekšskatījums",
            ),
            (
                "Changes appear here before you save.",
                "Änderungen werden erst beim Speichern übernommen.",
                "Izmaiņas tiks lietotas pēc saglabāšanas.",
            ),
            ("My workspace", "Mein Arbeitsbereich", "Mana darbvieta"),
            ("Projects", "Projekte", "Projekti"),
            ("Documents", "Dokumente", "Dokumenti"),
            ("sample items", "Beispielelemente", "parauga vienumi"),
            (
                "Close preview",
                "Vorschau schließen",
                "Aizvērt priekšskatījumu",
            ),
            ("Search…", "Suchen …", "Meklēt…"),
            ("Theme", "Theme", "Tēma"),
            ("Panels", "Panels", "Paneļi"),
            ("Layout", "Layout", "Izkārtojums"),
            ("Glass", "Glas", "Stikls"),
            (
                "Strong frosted glass",
                "Stark mattiertes Glas",
                "Spēcīgi matēts stikls",
            ),
            ("Colors", "Farben", "Krāsas"),
            ("Typography", "Schrift", "Tipogrāfija"),
            (
                "Item text size",
                "Dateinamen-Schriftgröße",
                "Vienumu teksta izmērs",
            ),
            (
                "Title text size",
                "Titel-Schriftgröße",
                "Virsraksta teksta izmērs",
            ),
            (
                "Tint opacity",
                "Deckkraft der Tönung",
                "Tonējuma necaurspīdīgums",
            ),
            ("List view", "Listenansicht", "Saraksta skats"),
            ("Icon view", "Symbolansicht", "Ikonu skats"),
            ("Header buttons", "Leisten-Schaltflächen", "Joslas pogas"),
            ("Panel corners", "Panel-Ecken", "Paneļa stūri"),
            ("Square", "Eckig", "Taisni"),
            ("Rounded", "Abgerundet", "Noapaļoti"),
            ("Visible", "Sichtbar", "Redzams"),
            ("Glass effect", "Glaseffekt", "Stikla efekts"),
            ("Frosted glass", "Mattes Glas", "Matēts stikls"),
            (
                "Clear glass (no blur)",
                "Klares Glas (ohne Unschärfe)",
                "Caurspīdīgs stikls (bez izplūšanas)",
            ),
            (
                "Solid (no transparency)",
                "Deckend (ohne Transparenz)",
                "Necaurspīdīgs",
            ),
            (
                "Tint opacity (10–100%)",
                "Deckkraft der Tönung (10–100 %)",
                "Tonējuma necaurredzamība (10–100%)",
            ),
            ("Background color", "Hintergrundfarbe", "Fona krāsa"),
            ("Color only", "Nur Farbe", "Tikai krāsa"),
            (
                "Picture: choose a section",
                "Bild: Ausschnitt wählen",
                "Attēls: izvēlēties daļu",
            ),
            ("Picture: stretched", "Bild: gestreckt", "Attēls: izstiepts"),
            ("Picture: tiled", "Bild: gekachelt", "Attēls: flīzēts"),
            ("Picture", "Bild", "Attēls"),
            ("No picture chosen", "Kein Bild gewählt", "Attēls nav izvēlēts"),
            (
                "Tone down picture",
                "Bild abdunkeln",
                "Aptumšot attēlu",
            ),
            ("Picture size", "Bildgröße", "Attēla izmērs"),
            (
                "Section: left to right",
                "Ausschnitt: links bis rechts",
                "Daļa: no kreisās uz labo",
            ),
            (
                "Section: top to bottom",
                "Ausschnitt: oben bis unten",
                "Daļa: no augšas uz leju",
            ),
            (
                "This picture cannot be shown. The panel uses its color.",
                "Dieses Bild lässt sich nicht anzeigen. Das Panel zeigt seine Farbe.",
                "Šo attēlu nevar parādīt. Panelis izmanto savu krāsu.",
            ),
            (
                "Picture values must be whole numbers within the slider.",
                "Bildwerte müssen ganze Zahlen innerhalb des Reglers sein.",
                "Attēla vērtībām jābūt veseliem skaitļiem slīdņa robežās.",
            ),
            ("Header color", "Leistenfarbe", "Joslas krāsa"),
            ("Text color", "Textfarbe", "Teksta krāsa"),
            (
                "Secondary text color",
                "Sekundäre Textfarbe",
                "Sekundārā teksta krāsa",
            ),
            ("Accent color", "Akzentfarbe", "Akcenta krāsa"),
            ("Font family", "Schriftart", "Fonts"),
            (
                "Item text size (9–24)",
                "Dateinamen: Schriftgröße (9–24)",
                "Vienumu teksta lielums (9–24)",
            ),
            (
                "Title text size (10–30)",
                "Titel: Schriftgröße (10–30)",
                "Virsraksta lielums (10–30)",
            ),
            (
                "Search visibility",
                "Sichtbarkeit der Suche",
                "Meklēšanas redzamība",
            ),
            (
                "Also when collapsed",
                "Auch eingeklappt anzeigen",
                "Arī sakļautā veidā",
            ),
            ("blank = inherit", "leer = übernehmen", "tukšs = mantot"),
            ("Customize…", "Anpassen …", "Pielāgot…"),
            (
                "Panel appearance…",
                "Panel-Darstellung …",
                "Paneļa izskats…",
            ),
            ("Panel appearance", "Panel-Darstellung", "Paneļa izskats"),
            (
                "Reset this panel to the theme",
                "Dieses Panel auf das Theme zurücksetzen",
                "Atjaunot šī paneļa tēmas iestatījumus",
            ),
            (
                "Reset all panel overrides to the theme",
                "Alle Panels auf das Theme zurücksetzen",
                "Atjaunot tēmas iestatījumus visiem paneļiem",
            ),
            (
                "Theme defaults and individual panels. Changes apply when you save.",
                "Theme und einzelne Panels anpassen. Änderungen werden beim Speichern übernommen.",
                "Pielāgojiet tēmu un paneļus. Izmaiņas stājas spēkā pēc saglabāšanas.",
            ),
            (
                "Inherit from theme, or customize this panel. Blank fields follow the theme.",
                "Vom Theme übernehmen oder selbst anpassen. Leere Felder folgen Theme oder Vorlage.",
                "Mantojiet no tēmas vai pielāgojiet paneli. Tukši lauki izmanto tēmu.",
            ),
            (
                "Tint opacity must be a whole number between 10 and 100.",
                "Die Deckkraft muss eine ganze Zahl zwischen 10 und 100 sein.",
                "Necaurredzamībai jābūt veselam skaitlim no 10 līdz 100.",
            ),
            (
                "Title size must be between 10 and 30.",
                "Die Titelgröße muss zwischen 10 und 30 liegen.",
                "Virsraksta lielumam jābūt no 10 līdz 30.",
            ),
            ("Layout builder", "Layout-Builder", "Izkārtojuma veidotājs"),
            (
                "Layout builder…",
                "Layout-Builder …",
                "Izkārtojuma veidotājs…",
            ),
            ("Panel bar style", "Leisten-Stil", "Paneļa joslas stils"),
            (
                "Panel bar style (theme)",
                "Leisten-Stil für das Theme",
                "Tēmas paneļu joslas stils",
            ),
            (
                "Inherit from theme",
                "Vom Theme übernehmen",
                "Mantot no tēmas",
            ),
            ("Clear line", "Klare Linie", "Skaidra līnija"),
            ("Compact pills", "Kompakte Kapseln", "Kompaktas cilnes"),
            (
                "Centered switch",
                "Zentrierter Umschalter",
                "Centrēts pārslēdzējs",
            ),
            ("Two rows", "Zwei Ebenen", "Divas rindas"),
            ("Floating center", "Schwebende Mitte", "Peldošs centrs"),
            (
                "Reset panel overrides to theme",
                "Alle Panels wieder vom Theme übernehmen lassen",
                "Atjaunot tēmas stilu visiem paneļiem",
            ),
            (
                "Choose a theme style or a different style for each panel.",
                "Einen Stil für das Theme oder eigene Stile pro Panel wählen.",
                "Izvēlieties tēmas stilu vai atsevišķu stilu katram panelim.",
            ),
            ("Keyboard shortcuts", "Tastenkürzel", "Īsinājumtaustiņi"),
            (
                "Show / hide panels",
                "Panels ein- / ausblenden",
                "Rādīt / slēpt paneļus",
            ),
            (
                "Bring panels forward temporarily",
                "Panels vorübergehend in den Vordergrund holen",
                "Īslaicīgi parādīt paneļus priekšplānā",
            ),
            (
                "Background (#RRGGBB)",
                "Hintergrund (#RRGGBB)",
                "Fons (#RRGGBB)",
            ),
            (
                "Header and buttons (#RRGGBB)",
                "Kopfzeile und Schaltflächen (#RRGGBB)",
                "Galvene un pogas (#RRGGBB)",
            ),
            ("Text (#RRGGBB)", "Textfarbe (#RRGGBB)", "Teksts (#RRGGBB)"),
            (
                "Accent (#RRGGBB)",
                "Akzentfarbe (#RRGGBB)",
                "Akcents (#RRGGBB)",
            ),
            ("Font family", "Schriftart", "Fonta saime"),
            (
                "Text size (9–24)",
                "Schriftgröße (9–24)",
                "Teksta lielums (9–24)",
            ),
            (
                "Colors must use #RRGGBB format.",
                "Bitte Farben im Format #RRGGBB eingeben.",
                "Krāsas jānorāda formātā #RRGGBB.",
            ),
            (
                "Text size must be between 9 and 24.",
                "Die Schriftgröße muss zwischen 9 und 24 liegen.",
                "Teksta lielumam jābūt no 9 līdz 24.",
            ),
            (
                "Use a shortcut such as Ctrl + Alt + H.",
                "Bitte ein Tastenkürzel wie Strg + Alt + H verwenden.",
                "Izmantojiet īsinājumtaustiņu, piemēram, Ctrl + Alt + H.",
            ),
            ("Language", "Sprache", "Valoda"),
            (
                "Start with Windows",
                "Mit Windows starten",
                "Palaist kopā ar Windows",
            ),
            (
                "Open DesktopPlus",
                "DesktopPlus öffnen",
                "Atvērt DesktopPlus",
            ),
            (
                "Exit DesktopPlus",
                "DesktopPlus beenden",
                "Aizvērt DesktopPlus",
            ),
            ("Toggle panels", "Panels umschalten", "Pārslēgt paneļus"),
            ("Properties", "Eigenschaften", "Rekvizīti"),
            ("New folder", "Neuer Ordner", "Jauna mape"),
            ("Detach tab", "Tab lösen", "Atdalīt cilni"),
            ("Details columns…", "Detailspalten …", "Detaļu kolonnas…"),
            (
                "Column settings",
                "Spalteneinstellungen",
                "Kolonnu iestatījumi",
            ),
            ("Your workspace", "Dein Arbeitsbereich", "Tava darbvieta"),
            ("WORKSPACE", "ARBEITSBEREICH", "DARBVIETA"),
            ("Overview", "Übersicht", "Pārskats"),
            ("Folder panel", "Ordner-Panel", "Mapes panelis"),
            ("Pinned list", "Angeheftete Liste", "Piesprausts saraksts"),
            (
                "Bring a folder to your desktop",
                "Ordner direkt auf dem Desktop",
                "Mape tieši darbvirsmā",
            ),
            (
                "Keep your favorites together",
                "Alles Wichtige an einem Ort",
                "Viss svarīgais vienuviet",
            ),
            (
                "Make it work your way.",
                "So, wie du am liebsten arbeitest.",
                "Pielāgo savam darba stilam.",
            ),
            ("More", "Weitere Optionen", "Vairāk"),
            (
                "Enter a font family.",
                "Bitte eine Schriftart eingeben.",
                "Ievadiet fonta saimi.",
            ),
            ("Panel title", "Panel-Name", "Paneļa nosaukums"),
            ("Tab name", "Tab-Name", "Cilnes nosaukums"),
            ("General", "Allgemein", "Vispārīgi"),
            ("Saved.", "Gespeichert.", "Saglabāts."),
            ("Header", "Kopfzeile", "Galvene"),
            ("Behavior", "Verhalten", "Uzvedība"),
            ("Columns", "Spalten", "Kolonnas"),
            ("Browse…", "Auswählen …", "Pārlūkot…"),
            ("Open folders", "Ordner öffnen", "Atvērt mapes"),
            ("Open files", "Dateien öffnen", "Atvērt failus"),
            ("Inside the panel", "Innerhalb des Panels", "Panelī"),
            ("In File Explorer", "Im Datei-Explorer", "Failu pārlūkā"),
            ("Double-click", "Mit Doppelklick", "Ar dubultklikšķi"),
            ("Single-click", "Mit einfachem Klick", "Ar vienu klikšķi"),
            ("View mode", "Ansichtsmodus", "Skata režīms"),
            ("Appearance preset", "Design-Vorlage", "Izskata iestatījums"),
            (
                "Use global appearance",
                "Globales Design verwenden",
                "Lietot kopējo izskatu",
            ),
            (
                "Fit width to contents",
                "Breite an Inhalt anpassen",
                "Pielāgot platumu saturam",
            ),
            (
                "Fit height to contents",
                "Höhe an Inhalt anpassen",
                "Pielāgot augstumu saturam",
            ),
            (
                "Search in the header",
                "Suche in der Kopfzeile",
                "Meklēšana galvenē",
            ),
            ("Search button", "Suchsymbol", "Meklēšanas poga"),
            ("Search field", "Suchfeld", "Meklēšanas lauks"),
            (
                "Search only when expanded",
                "Suche nur im ausgeklappten Panel",
                "Meklēšana tikai izvērstā panelī",
            ),
            ("Settings button", "Einstellungssymbol", "Iestatījumu poga"),
            ("Always visible", "Immer sichtbar", "Vienmēr redzams"),
            (
                "Only when expanded",
                "Nur ausgeklappt sichtbar",
                "Tikai izvērstā veidā",
            ),
            (
                "Title and tab alignment",
                "Ausrichtung von Titel und Tabs",
                "Nosaukuma un ciļņu izlīdzināšana",
            ),
            ("Left", "Links", "Pa kreisi"),
            ("Center", "Zentriert", "Centrā"),
            ("Right", "Rechts", "Pa labi"),
            (
                "Show close button",
                "Schließen-Symbol anzeigen",
                "Rādīt aizvēršanas pogu",
            ),
            (
                "Show Empty Recycle Bin button",
                "Schaltfläche zum Leeren des Papierkorbs",
                "Rādīt atkritnes iztukšošanas pogu",
            ),
            (
                "Show clear button",
                "Leeren-Symbol anzeigen",
                "Rādīt iztukšošanas pogu",
            ),
            ("Move panel", "Panel verschieben", "Pārvietot paneli"),
            (
                "Drag to resize; double-click to fit width, then height.",
                "Ziehen zum Vergrößern; Doppelklick passt erst die Breite, dann die Höhe an.",
                "Velciet izmēra maiņai; dubultklikšķis pielāgo platumu, pēc tam augstumu.",
            ),
            (
                "Drag the header",
                "An der Kopfzeile ziehen",
                "Vilkt aiz galvenes",
            ),
            (
                "Drag handle only",
                "Nur am Verschiebegriff ziehen",
                "Vilkt tikai aiz roktura",
            ),
            (
                "Lock position and size",
                "Position und Größe sperren",
                "Bloķēt pozīciju un izmēru",
            ),
            ("Collapse panel", "Panel einklappen", "Sakļaut paneli"),
            (
                "Button and double-click",
                "Schaltfläche und Doppelklick",
                "Poga un dubultklikšķis",
            ),
            ("Button only", "Nur Schaltfläche", "Tikai poga"),
            (
                "Double-click only",
                "Nur Doppelklick",
                "Tikai dubultklikšķis",
            ),
            (
                "Expand on mouse hover",
                "Bei Mausberührung aufklappen",
                "Izvērst, novietojot peles rādītāju",
            ),
            (
                "Parent folder navigation",
                "Zum übergeordneten Ordner",
                "Vecākmapes navigācija",
            ),
            (
                "Back button in header",
                "Zurück-Pfeil in der Kopfzeile",
                "Atpakaļpoga galvenē",
            ),
            (
                "Parent folder in file list",
                "Übergeordneter Ordner in der Dateiliste",
                "Vecākmape failu sarakstā",
            ),
            (
                "Enter a name for the panel and tab.",
                "Bitte Namen für Panel und Tab eingeben.",
                "Ievadiet paneļa un cilnes nosaukumu.",
            ),
            (
                "Choose an existing home folder.",
                "Bitte einen vorhandenen Startordner wählen.",
                "Izvēlieties esošu sākuma mapi.",
            ),
            ("Your panels", "Deine Panels", "Tavi paneļi"),
            ("Show selected", "Einblenden", "Rādīt atlasītos"),
            ("Manage tabs", "Tabs verwalten", "Pārvaldīt cilnes"),
            ("Visible tabs", "Sichtbare Tabs", "Redzamās cilnes"),
            ("Hide tab", "Tab ausblenden", "Paslēpt cilni"),
            (
                "Hidden tabs are kept.",
                "Ausgeblendete Tabs bleiben erhalten.",
                "Paslēptās cilnes tiek saglabātas.",
            ),
            ("Hide selected", "Ausblenden", "Paslēpt atlasītos"),
            (
                "Space: show/hide · Right-click: more actions",
                "Leertaste: ein/aus · Rechtsklick: weitere Aktionen",
                "Atstarpe: rādīt/slēpt · Labais klikšķis: citas darbības",
            ),
            ("Parent folder", "Übergeordneter Ordner", "Vecākmape"),
            ("Home folder", "Startordner", "Sākuma mape"),
            ("Add tab", "Tab hinzufügen", "Pievienot cilni"),
            (
                "Collapse / expand",
                "Einklappen / ausklappen",
                "Sakļaut / izvērst",
            ),
            ("panels", "Panels", "paneļi"),
            (
                "Search files and folders…",
                "Dateien und Ordner suchen …",
                "Meklēt failus un mapes…",
            ),
            ("{count} items", "{count} Elemente", "{count} vienumi"),
            (
                "{count} pinned files",
                "{count} angeheftete Dateien",
                "{count} piesprausti faili",
            ),
            (
                "{count} panels · Double-click to open",
                "{count} Panels · Mit Doppelklick öffnen",
                "{count} paneļi · Atvērt ar dubultklikšķi",
            ),
            (
                "Updating search…",
                "Suche wird vorbereitet …",
                "Meklēšana tiek sagatavota…",
            ),
            ("Search ready", "Suche bereit", "Meklēšana gatava"),
            ("Pinned files", "Angeheftete Dateien", "Piesprausti faili"),
            ("No results", "Keine Treffer", "Nav rezultātu"),
            (
                "Try a different search term.",
                "Versuche einen anderen Suchbegriff.",
                "Mēģini citu meklēšanas vārdu.",
            ),
            (
                "Make room for what matters.",
                "Platz für das Wesentliche.",
                "Vieta svarīgākajam.",
            ),
            (
                "Create a panel to keep your files close.",
                "Erstelle ein Panel für deine wichtigsten Dateien.",
                "Izveido paneli saviem failiem.",
            ),
            (
                "Recycle Bin is empty",
                "Der Papierkorb ist leer",
                "Atkritne ir tukša",
            ),
            (
                "Deleted files will appear here.",
                "Gelöschte Dateien erscheinen hier.",
                "Šeit parādīsies dzēstie faili.",
            ),
            ("No photos yet", "Noch keine Bilder", "Vēl nav attēlu"),
            (
                "Add images to this folder to see them here.",
                "Füge Bilder hinzu, um sie hier zu sehen.",
                "Pievieno attēlus šai mapei.",
            ),
            (
                "Your favorites, together",
                "Deine Favoriten an einem Ort",
                "Tavi favorīti vienuviet",
            ),
            (
                "Drop files or folders here to pin them.",
                "Dateien oder Ordner zum Anheften hierher ziehen.",
                "Ievelc šeit failus vai mapes.",
            ),
            (
                "This folder is empty",
                "Dieser Ordner ist leer",
                "Šī mape ir tukša",
            ),
            (
                "Drop files or folders here to add them.",
                "Dateien oder Ordner hierher ziehen.",
                "Ievelc šeit failus vai mapes.",
            ),
            ("Folder", "Ordner", "Mape"),
            ("File", "Datei", "Fails"),
            ("Deleted item", "Gelöschtes Element", "Dzēsts vienums"),
            ("Dimensions", "Abmessungen", "Izmēri"),
            ("Recycle Bin", "Papierkorb", "Atkritne"),
            ("Empty folder…", "Ordner leeren…", "Iztukšot mapi…"),
            ("Empty folder?", "Ordner leeren?", "Iztukšot mapi?"),
            (
                "Clear pinned list…",
                "Dateiliste leeren…",
                "Notīrīt piesprausto sarakstu…",
            ),
            (
                "Clear pinned list?",
                "Dateiliste leeren?",
                "Notīrīt piesprausto sarakstu?",
            ),
            ("Clear", "Leeren", "Notīrīt"),
            (
                "No folder to empty.",
                "Kein Ordner zum Leeren vorhanden.",
                "Nav mapes, ko iztukšot.",
            ),
            (
                "Move all {count} items, including hidden items and subfolders, to the Recycle Bin.",
                "Alle {count} Elemente, einschließlich versteckter Elemente und Unterordner, in den Papierkorb verschieben.",
                "Pārvietot visus {count} vienumus, tostarp slēptos vienumus un apakšmapes, uz atkritni.",
            ),
            (
                "Remove {count} references from this list. The original files are kept. Items from the desktop return to it.",
                "{count} Verweise aus dieser Liste entfernen. Die Originaldateien bleiben erhalten. Was vom Desktop kam, liegt danach wieder dort.",
                "Noņemt {count} atsauces no šī saraksta. Sākotnējie faili tiks saglabāti. Vienumi no darbvirsmas atgriezīsies tajā.",
            ),
            ("Auto-sort", "Auto-Sortierung", "Automātiskā kārtošana"),
            (
                "Your desktop, organized.",
                "Dein Desktop, organisiert.",
                "Sakārtota darbvirsma.",
            ),
            ("+ Folder panel", "+ Ordner-Panel", "+ Mapes panelis"),
            ("+ Pinned list", "+ Dateiliste", "+ Piesprausta liste"),
            ("Show / hide", "Zeigen / verbergen", "Rādīt / paslēpt"),
            ("Settings", "Einstellungen", "Iestatījumi"),
            ("Folder / source", "Ordner / Quelle", "Mape / avots"),
            ("Visible", "Sichtbar", "Redzams"),
            ("Hidden", "Verborgen", "Paslēpts"),
            ("View", "Ansicht", "Skats"),
            ("Options", "Optionen", "Opcijas"),
            ("Home", "Start", "Sākums"),
            (
                "Search this folder and subfolders…",
                "Diesen Ordner und Unterordner durchsuchen…",
                "Meklēt mapē un apakšmapēs…",
            ),
            ("Loading…", "Wird geladen…", "Notiek ielāde…"),
            ("Test", "Testen", "Pārbaudīt"),
            ("invoice.pdf", "rechnung.pdf", "invoice.pdf"),
            (
                "Cannot open {item}",
                "Öffnen nicht möglich: {item}",
                "Nevar atvērt: {item}",
            ),
            (
                "This folder is not available",
                "Dieser Ordner ist nicht erreichbar",
                "Šī mape nav pieejama",
            ),
            (
                "It appears here again as soon as Windows can open it.",
                "Er erscheint hier wieder, sobald Windows ihn öffnen kann.",
                "Tā šeit atkal parādīsies, tiklīdz Windows varēs to atvērt.",
            ),
            (
                "The Recycle Bin is not available",
                "Der Papierkorb ist nicht erreichbar",
                "Atkritne nav pieejama",
            ),
            (
                "Transparency effects are off in Windows, so this glass shows only its color.",
                "Die Transparenzeffekte von Windows sind aus, dieses Glas zeigt nur seine Farbe.",
                "Windows caurspīdīguma efekti ir izslēgti, tāpēc šis stikls rāda tikai krāsu.",
            ),
            ("Save", "Speichern", "Saglabāt"),
            ("Cancel", "Abbrechen", "Atcelt"),
            ("Show in Explorer", "Im Explorer anzeigen", "Rādīt pārlūkā"),
            (
                "New folder panel",
                "Neues Ordner-Panel",
                "Jauns mapes panelis",
            ),
            (
                "New pinned list",
                "Neue Dateiliste",
                "Jauna piesprausta liste",
            ),
            (
                "New Recycle Bin panel",
                "Neues Papierkorb-Panel",
                "Jauns atkritnes panelis",
            ),
            (
                "Windows context menu…",
                "Windows-Kontextmenü…",
                "Windows kontekstizvēlne…",
            ),
            (
                "Empty Recycle Bin…",
                "Papierkorb leeren…",
                "Iztukšot atkritni…",
            ),
            (
                "Move tab left",
                "Tab nach links",
                "Pārvietot cilni pa kreisi",
            ),
            (
                "Move tab right",
                "Tab nach rechts",
                "Pārvietot cilni pa labi",
            ),
            (
                "Merge into another panel",
                "Mit anderem Panel verbinden",
                "Apvienot ar citu paneli",
            ),
            (
                "Panel settings",
                "Panel-Einstellungen",
                "Paneļa iestatījumi",
            ),
            ("Home folder", "Startordner", "Sākuma mape"),
            (
                "General settings",
                "Allgemeine Einstellungen",
                "Vispārīgie iestatījumi",
            ),
            (
                "When closing the main window",
                "Beim Schließen des Hauptfensters",
                "Aizverot galveno logu",
            ),
            (
                "Minimize to tray",
                "In den Infobereich minimieren",
                "Minimizēt sistēmas teknē",
            ),
            (
                "Open settings folder",
                "Einstellungsordner öffnen",
                "Atvērt iestatījumu mapi",
            ),
            (
                "Save current layout…",
                "Aktuelles Layout speichern…",
                "Saglabāt pašreizējo izkārtojumu…",
            ),
            (
                "Restore this backup",
                "Dieses Backup wiederherstellen",
                "Atjaunot šo dublējumu",
            ),
            (
                "Delete this backup",
                "Dieses Backup löschen",
                "Dzēst šo dublējumu",
            ),
            (
                "Import language JSON…",
                "Sprach-JSON importieren…",
                "Importēt valodas JSON…",
            ),
            ("Show panel", "Panel anzeigen", "Rādīt paneli"),
            ("Hide panel", "Panel verbergen", "Paslēpt paneli"),
            ("Remove panel", "Panel entfernen", "Noņemt paneli"),
            (
                "Open folders in Explorer",
                "Ordner im Explorer öffnen",
                "Atvērt mapes pārlūkā",
            ),
            (
                "Open items with one click",
                "Elemente mit einem Klick öffnen",
                "Atvērt vienumus ar vienu klikšķi",
            ),
            ("Choose a folder", "Ordner wählen", "Izvēlies mapi"),
            ("Try it out", "Ausprobieren", "Izmēģini"),
            ("Done", "Fertig", "Gatavs"),
            (
                "Your first panel",
                "Dein erstes Panel",
                "Tavs pirmais panelis",
            ),
            (
                "A panel is a small window on your desktop that shows what is in a folder. Which folder would you like to keep in view?",
                "Ein Panel ist ein kleines Fenster auf dem Desktop, das den Inhalt eines Ordners zeigt. Welchen Ordner möchtest du immer im Blick haben?",
                "Panelis ir neliels logs uz darbvirsmas, kas rāda mapes saturu. Kuru mapi vēlies vienmēr redzēt?",
            ),
            (
                "Your files stay where they are. Nothing is moved.",
                "Deine Dateien bleiben, wo sie sind. Es wird nichts verschoben.",
                "Tavi faili paliek savā vietā. Nekas netiek pārvietots.",
            ),
            ("Another folder", "Anderer Ordner", "Cita mape"),
            ("Pick one yourself", "Selbst aussuchen", "Izvēlies pats"),
            (
                "Letters, tables, notes",
                "Briefe, Tabellen, Notizen",
                "Vēstules, tabulas, piezīmes",
            ),
            (
                "Saved from the internet",
                "Aus dem Internet geladen",
                "Lejupielādēts no interneta",
            ),
            ("Pictures", "Bilder", "Attēli"),
            (
                "Photos and images",
                "Fotos und andere Bilder",
                "Fotogrāfijas un attēli",
            ),
            (
                "This is your panel",
                "Das ist dein Panel",
                "Šis ir tavs panelis",
            ),
            (
                "“{name}” is now on your desktop. Give it a try:",
                "„{name}“ liegt jetzt auf deinem Desktop. Probier es gleich aus:",
                "„{name}” tagad ir uz tavas darbvirsmas. Izmēģini:",
            ),
            ("Move it", "Verschieben", "Pārvieto to"),
            (
                "Drag the panel by the bar at its top.",
                "Ziehe das Panel oben an seiner Kopfzeile.",
                "Velc paneli aiz joslas tā augšpusē.",
            ),
            ("Change its size", "Größe ändern", "Maini izmēru"),
            (
                "Drag the corner at the bottom right.",
                "Ziehe an der Ecke unten rechts.",
                "Velc apakšējo labo stūri.",
            ),
            ("You are all set!", "Geschafft!", "Viss gatavs!"),
            (
                "Your panel is ready. Good to know:",
                "Dein Panel ist fertig. Gut zu wissen:",
                "Tavs panelis ir gatavs. Noderīgi zināt:",
            ),
            (
                "It is the real folder",
                "Es ist der echte Ordner",
                "Tā ir īstā mape",
            ),
            (
                "Double-click opens a file. If you delete a file here, it is also gone from the folder and lies in the Recycle Bin.",
                "Ein Doppelklick öffnet eine Datei. Löschst du sie hier, ist sie auch im Ordner weg und liegt im Papierkorb.",
                "Dubultklikšķis atver failu. Ja to šeit izdzēs, tas pazūd arī no mapes un nonāk atkritnē.",
            ),
            (
                "Finding everything again",
                "Alles wiederfinden",
                "Kā visu atrast",
            ),
            (
                "Hold {shortcut} to bring your panels in front of other windows. The program itself is next to the clock.",
                "Halte {shortcut} gedrückt, um Panels vor andere Fenster zu holen. Das Programm selbst findest du neben der Uhr.",
                "Turi nospiestu {shortcut}, lai paneļus parādītu virs citiem logiem. Pati programma ir blakus pulkstenim.",
            ),
            (
                "Your panels are then there right after you switch on.",
                "Dann sind deine Panels nach dem Einschalten gleich da.",
                "Tad paneļi būs redzami uzreiz pēc ieslēgšanas.",
            ),
            ("Skip", "Überspringen", "Izlaist"),
            (
                "Choose another folder",
                "Anderen Ordner wählen",
                "Izvēlēties citu mapi",
            ),
            ("Next", "Weiter", "Tālāk"),
            (
                "Add another panel",
                "Weiteres Panel anlegen",
                "Pievienot vēl paneli",
            ),
            ("Go to overview", "Zur Übersicht", "Uz pārskatu"),
            ("Show introduction", "Einführung anzeigen", "Rādīt ievadu"),
            ("Ctrl", "Strg", "Ctrl"),
            (
                "Put back on the desktop",
                "Auf den Desktop zurücklegen",
                "Atlikt atpakaļ uz darbvirsmas",
            ),
            (
                "These icons are on the desktop of all users of this computer:\n{names}\n\nIf they move into the panel, they disappear for everyone. Windows may ask for permission. If you remove them from the panel later, they return to your own desktop.\n\nMove them? With No they stay there, and you can still open them from the panel.",
                "Diese Symbole liegen auf dem Desktop für alle Benutzer dieses Computers:\n{names}\n\nWandern sie in das Panel, verschwinden sie bei allen. Windows fragt dafür eventuell nach deiner Erlaubnis. Nimmst du sie später wieder heraus, liegen sie auf deinem eigenen Desktop.\n\nVerschieben? Bei Nein bleiben sie dort liegen und lassen sich trotzdem aus dem Panel öffnen.",
                "Šīs ikonas atrodas visu šī datora lietotāju darbvirsmā:\n{names}\n\nJa tās pārvieto panelī, tās pazūd visiem. Windows var lūgt atļauju. Ja tās vēlāk izņem no paneļa, tās atgriežas tavā darbvirsmā.\n\nPārvietot? Izvēloties Nē, tās paliek turpat un tās joprojām var atvērt no paneļa.",
            ),
            (
                "These items stay on the desktop. The panel only refers to them:",
                "Diese Elemente bleiben auf dem Desktop. Das Panel verweist nur darauf:",
                "Šie vienumi paliek uz darbvirsmas. Panelis tikai norāda uz tiem:",
            ),
            (
                "These items could not return to the desktop. The program tries again at the next start:",
                "Diese Elemente konnten nicht auf den Desktop zurück. Das Programm versucht es beim nächsten Start noch einmal:",
                "Šos vienumus neizdevās atlikt uz darbvirsmas. Programma mēģinās vēlreiz nākamajā palaišanas reizē:",
            ),
            (
                "Items back on the desktop: {count}",
                "Wieder auf dem Desktop: {count}",
                "Atkal uz darbvirsmas: {count}",
            ),
            (
                "Windows did not allow it.",
                "Windows hat es nicht erlaubt.",
                "Windows to neatļāva.",
            ),
        ]
        .iter()
        .chain(guides::TEXTS)
        .chain(arrange::TEXTS)
        {
            phrases.insert(
                (*source).into(),
                (*if code == "de" { german } else { latvian }).into(),
            );
        }
    }
    use_edition_name(&mut phrases);
    CURRENT.with(|current| *current.borrow_mut() = phrases);
}
/// The source texts keep the original name, which keeps them easy to compare with
/// the original project. Only what is shown uses the name of this edition.
fn use_edition_name(phrases: &mut HashMap<String, String>) {
    for source in [
        "DesktopPlus is up to date.",
        "Exit DesktopPlus",
        "Open DesktopPlus",
        "Version {version} is ready. Install now and restart DesktopPlus?",
    ] {
        phrases
            .entry(source.to_owned())
            .or_insert_with(|| source.to_owned());
    }
    for target in phrases.values_mut() {
        if target.contains("DesktopPlus") && !target.contains(crate::APP_NAME) {
            *target = target.replace("DesktopPlus", crate::APP_NAME);
        }
    }
}
/// Whether the selected language has its own text for an English source.
#[cfg(test)]
pub fn known(source: &str) -> bool {
    CURRENT.with(|current| {
        let current = current.borrow();
        current.contains_key(source) || !current.contains_key("What can I help you with?")
    })
}
pub fn text(source: &str) -> String {
    let (label, shortcut) = source
        .split_once('\t')
        .map_or((source, None), |(label, shortcut)| (label, Some(shortcut)));
    let translated = CURRENT
        .with(|current| current.borrow().get(label).cloned())
        .unwrap_or_else(|| label.to_owned());
    if let Some(shortcut) = shortcut {
        format!("{translated}\t{shortcut}")
    } else {
        translated
    }
}
pub fn read(path: &Path) -> Result<(String, String, serde_json::Map<String, Value>), String> {
    if std::fs::metadata(path).map_err(|e| e.to_string())?.len() > 4 * 1024 * 1024 {
        return Err("Language file is too large.".into());
    }
    let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let value: Value =
        serde_json::from_str(source.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let resources = value
        .get("resources")
        .and_then(Value::as_object)
        .and_then(|map| map.iter().next());
    let code = value
        .get("code")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| resources.map(|(code, _)| code.to_owned()))
        .or_else(|| {
            path.file_stem()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_default();
    if code.is_empty()
        || code.len() > 32
        || !code
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        return Err("Invalid language code.".into());
    }
    let name =
        crate::text_encoding::repair(value.get("name").and_then(Value::as_str).unwrap_or(&code));
    let source = resources
        .map(|(_, value)| value.get("translation").unwrap_or(value))
        .or_else(|| value.get("translations"))
        .unwrap_or(&value);
    let mut translations = serde_json::Map::new();
    if let Some(source) = source.as_object() {
        for (key, value) in source {
            let Some(text) = value.as_str() else {
                continue;
            };
            let key = if key.starts_with("Loc.") {
                key.clone()
            } else {
                format!("Loc.{key}")
            };
            if bundled()["en"].get(&key).is_some() {
                translations.insert(key, Value::String(crate::text_encoding::repair(text)));
            }
        }
    }
    if translations.is_empty() {
        return Err("No supported translations were found.".into());
    }
    Ok((code, name, translations))
}
pub fn languages(directory: &Path) -> Vec<(String, String)> {
    let mut languages = vec![
        ("en".into(), "English".into()),
        ("de".into(), "Deutsch".into()),
        ("lv".into(), "Latviešu".into()),
    ];
    for directory in [
        crate::config::app_data().join("DesktopPlus/Languages"),
        directory.to_owned(),
    ] {
        if let Ok(files) = std::fs::read_dir(directory) {
            for file in files.filter_map(Result::ok) {
                if file.path().extension().is_some_and(|ext| ext == "json") {
                    if let Ok((code, name, _)) = read(&file.path()) {
                        if !languages.iter().any(|(existing, _)| existing == &code) {
                            languages.push((code, name));
                        }
                    }
                }
            }
        }
    }
    languages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shown_texts_use_the_name_of_this_edition() {
        let directory = std::env::temp_dir().join(crate::model::new_id());
        for (code, update, open) in [
            ("en", "DesktopPlus M is up to date.", "Open DesktopPlus M"),
            ("de", "DesktopPlus M ist aktuell.", "DesktopPlus M öffnen"),
            (
                "lv",
                "DesktopPlus M ir atjaunināts.",
                "Atvērt DesktopPlus M",
            ),
        ] {
            configure(code, &directory);
            assert_eq!(text("DesktopPlus is up to date."), update);
            assert_eq!(text("Open DesktopPlus"), open);
            CURRENT.with(|current| {
                for target in current.borrow().values() {
                    assert_eq!(
                        target.matches("DesktopPlus").count(),
                        target.matches(crate::APP_NAME).count(),
                        "{target}"
                    );
                }
            });
        }
        configure("en", &directory);
    }
    #[test]
    fn dialogs_backups_and_views_are_translated() {
        let directory = std::env::temp_dir().join(crate::model::new_id());
        for code in ["de", "lv"] {
            configure(code, &directory);
            for source in [
                "Icons",
                "Photos",
                "Rename item",
                "Folder name",
                "Save layout",
                "Restore this layout and its recorded file moves? A safety backup will be created first.",
                "Delete this backup? Your files will not be deleted.",
                "Restore before uninstall",
                "Sorting desktop…",
                crate::backup::BEFORE_SORT,
                crate::backup::MANUAL,
                "Before removing panel",
                "Before changing tabs",
                "Before applying layout",
                "Before restore",
                "Before uninstall restore",
                "Before changing the storage location",
                "earlier files",
            ] {
                assert_ne!(text(source), source, "{code}");
            }
        }
        configure("en", &directory);
    }
    #[test]
    fn imported_language_text_recovers_encoding_and_preserves_unicode() {
        let directory = std::env::temp_dir().join(crate::model::new_id());
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("test.json");
        let value = serde_json::json!({
            "code": "test",
            "name": "FranÃƒÂ§ais 日本語",
            "translations": {
                "AutoSortRuleShortcuts": "VerknÃƒÂ¼pfungen",
                "Loc.AutoSortRuleInstallers": "Büro – Latviešu 😀"
            }
        });
        std::fs::write(&path, format!("\u{feff}{value}")).unwrap();
        let (code, name, translations) = read(&path).unwrap();
        assert_eq!(code, "test");
        assert_eq!(name, "Français 日本語");
        assert_eq!(translations["Loc.AutoSortRuleShortcuts"], "Verknüpfungen");
        assert_eq!(
            translations["Loc.AutoSortRuleInstallers"],
            "Büro – Latviešu 😀"
        );
        configure("test", &directory);
        assert_eq!(text("Shortcuts"), "Verknüpfungen");
        assert_eq!(text("Shortcuts\tCtrl+U"), "Verknüpfungen\tCtrl+U");
        configure("en", &directory);
        std::fs::remove_dir_all(directory).unwrap();
    }
}
