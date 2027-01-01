# Your own language

[[Deutsche Fassung|Eigene-Sprache]]

You can translate the whole program into any language. It saves all its texts in one file, you translate them and bring them back into the program.

## 1. Save the language file

1. Click **General** on the left and then **Export language file…**.
2. Enter the name of the language, for example `Français`.
3. Enter a short code, for example `fr`. The codes `en`, `de` and `lv` are already taken. If you only want to change the English texts a little, use `en-own`, for example.
4. Under **Start with**, choose empty translations or one of the existing languages as a template.
5. Click **Export** and choose where to save the file.

![Export a language file](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/en/98-export-language.png)

## 2. Translate

1. Right-click the file, choose **Open with** and then **Notepad**.
2. Each line has the English text on the left and your translation on the right. Write between the quotation marks on the right:

   ```
   "Back": "Retour",
   "Question {number} of {total}": "Question {number} sur {total}",
   ```

3. Save the file.

This is important:

- Leave the text on the left as it is.
- The program replaces words in curly brackets, such as `{number}`, with a number or a name. They must also be in your translation, in any order.
- Write a quotation mark inside a text as `\"` and a new line as `\n`.
- You do not have to translate everything at once. What is empty appears in English.

## 3. Bring it into the program

1. Under **General**, click **Import language file…** and choose your file.
2. If the language already exists, the program asks whether to replace it.
3. You then see how many texts are translated and how many stay in English. The language is set right away.

If the program reports an error, it names the line. Most of the time, a quotation mark or a comma is missing there or in the line before. The language you had before stays set.

## Continue later

Choose your language under **General** and click **Export language file…** again. The name, the code and all finished translations are already filled in. You recognize texts that came with a new version by the empty quotation marks.

The file only contains texts of the program, no settings and no names of your panels or folders. So you can share it without worries.
