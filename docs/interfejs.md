# Audyt interfejsu Embervale

Pierwszy obraz w `references/` wyznacza rozmieszczenie HUD-u. Z drugiego
wynika podział dużych okien na nagłówek, zawartość i pola przedmiotów.
Gra zachowuje własne ikony, postać 3D i nazwy czynności.

| Obszar | Problem | Zmiana |
| --- | --- | --- |
| Menu główne, światy, pauza i ładowanie | Ozdobne narożniki przyciągały wzrok równie mocno jak przyciski. | Stalowy pas oddziela tytuł od akcji. Drobne złote detale pozostają na krawędziach. |
| Ustawienia, grafika, sterowanie, edytor | Tytuły miały różne rozmiary. Pierwszy rząd kontrolek wymagał odstępu od nowego separatora. | Wspólny nagłówek ma stałą wysokość. Profil i próbki kolorów mają ciemne tło. |
| Postać, rozwój, warsztat i skrzynia | Puste pola wyglądały jak przyciski. W podglądzie plecaka pasek gry zachodził na zamknięcie. | Ciemne gniazda, podświetlenie wyboru, statystyki w osobnym polu i tylko jeden pasek skrótów. |
| HUD, cel, pancerz i mapa | Szerokie mierniki ograniczały miejsce na opis celu. Teren prześwitywał przez paski. | Mniejszy portret, krótsze paski, ciemniejsze tła i mniejsza minimapa. Duża mapa zachowuje skalę. |
| Magia | Tekst efektów przy lewej krawędzi mógł wychodzić poza ekran. Podpowiedzi koła traciły kontrast na jasnym tle. | Efekty z ikonami po prawej stronie i osobne tła opisów koła. |

## Utrzymanie

Paleta znajduje się w `src/theme.rs`. Tło nagłówka w `tools/ui_skin.py`
kończy się na wysokości 70 px. Przy zmianie tej wartości sprawdź margines
cięcia w `menu::frame`, wysokość `Style::heading` i górny odstęp w
`menu/render.rs`. Ekran główny i ekwipunek mają własne pierwsze wiersze.

Przy odbiorze sprawdź długie nazwy światów, oba języki, małe okno,
przeciąganie między skrzynią a plecakiem i jednoczesne działanie obu czarów.
