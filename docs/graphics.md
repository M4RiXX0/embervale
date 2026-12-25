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

- **Chmury** sterują kryciem w shaderze własnego nieba; ustawienie działa po włączeniu
  opcji Lżejsze efekty (przy atmosferze Bevy nie jest używany shader sky.wgsl).
- **Bloom** jest niezależny od trybu lekkiego nieba i można go włączyć również wtedy,
  gdy używana jest atmosfera Bevy.
- **Lżejsze efekty** przełączają własne stylizowane niebo z teksturą chmur i sprzętowym
  filtrowaniem cieni na atmosferę Bevy i filtrowanie Gaussian.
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
