# Wbudowane shadery i ustawienia grafiki

Embervale korzysta z własnych rozszerzeń materiałów Bevy i shaderów WGSL. Nie wymaga
zewnętrznych shader packów. Ustawienia grafiki zapisują wybrany wygląd, a parametry
materiałów są aktualizowane dopiero po zastosowaniu zmian.

## Style obrazu

- **Naturalny** — neutralna saturacja i kontrast, bez dodatkowego ocieplenia.
- **Vibrant** — mocniejsza saturacja, lekko podniesiony kontrast i cieplejsze światło.
- **Filmowy** — bardziej stonowane kolory, wyższy kontrast i cieplejsze światło.

Styl jest przekazywany do shaderów terenu i nieba przez uniformy visuals. Nie tworzy
nowych materiałów dla każdego chunka i nie wymaga przebudowy geometrii.

## Niezależne efekty

- **Chmury** są częścią własnego shadera nieba i pozostają widoczne niezależnie
  od wybranego filtrowania cieni. Ich pokrycie można regulować w zakresie 0–100%.
- **Filtrowanie cieni** wybiera sprzętowe filtrowanie 2×2 albo filtrowanie Gaussian;
  nie przełącza już całego modelu nieba.
- **Mgła dystansowa** ma osobny przełącznik i nie zależy od zasięgu widoku.
- **Bloom** jest niezależny od nieba, mgły i jakości obrazu.
- **Jakość obrazu** steruje MSAA i rozdzielczością map cieni; **Cienie** można wyłączyć
  niezależnie.

## Punkty rozszerzeń

src/graphics.rs przechowuje trwałe ustawienia i mapowanie stylów na uniformy.
src/lighting.rs buduje materiał nieba, a src/main.rs materiał terenu.
assets/shaders/sky.wgsl i assets/shaders/terrain.wgsl są miejscami na kolejne
efekty. terrain_depth.wgsl pozostaje shaderem prepassu alfa i nie musi powtarzać
kolorowania fragmentów.

Kolejne etapy mogą dodać niezależne sterowanie mgłą, ekspozycją, animacją chmur,
poświatą słońca i profilem jakości próbkowania. Kosztowne efekty powinny mieć własne
przełączniki oraz rozsądne wartości domyślne, aby nie obciążać każdej klatki dodatkowymi
przebiegami renderowania.
