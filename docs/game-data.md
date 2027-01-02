# Dane gry i balans

Definicje w `assets/data/` zawierają parametry i klucze tłumaczeń.
Rust określa zachowanie i sprawdza poprawność danych. Każdy z obecnych
katalogów jest wczytywany przy pierwszym użyciu i przechowywany w `OnceLock`.
Po edycji RON uruchom grę ponownie. Niepoprawny katalog może przerwać start
lub pierwsze użycie mechaniki.

| Plik w `assets/data/` | Zawartość | Gdzie sprawdzić reguły |
| --- | --- | --- |
| `seasons.ron` | Długość dnia, barwy roślin i tempo wzrostu | `src/lighting/calendar.rs` |
| `survival.ron` | Sytość, nawodnienie, odpoczynek, jedzenie i picie | `src/game/needs.rs`, `src/game/training.rs` |
| `camp.ron` | Przepisy obozowe, opał, czas pieczenia | `src/game/camp.rs` |
| `wildlife.ron` | Gatunki, ruch, siedliska, HP i łupy | `src/life/wildlife.rs`, `src/life/wildlife/hunting.rs` |
| `recipes.ron` | Składnik, liczba sztuk, produkt, liczba sztuk | `src/pack.rs`, `src/menu/inventory.rs` |
| `spells.ron` | Identyfikator, klucz nazwy, koszt many, poziom, Intelekt, Magia i kolor | `src/magic.rs`, `src/magic/wheel.rs` |
| `races.ron` | HP i MP na start i przy awansie, palety postaci | `src/avatar.rs`, `src/game/progression.rs` |
| `gear_layers.ron` | Warstwy pancerza, koszty, lina i ochrona | `src/game/gear.rs` |
| `tools.ron` | Narzędzia, głowice, obrażenia, czas ataku i trwałość | `src/game.rs`, `src/pack.rs` |

## Fauna

Każdy gatunek występuje w katalogu raz. `speed` określa prędkość ucieczki
(1–6 bloków/s), `alert` zasięg reakcji (2–12 bloków), a `group` górną granicę
liczby zwierząt w grupie (1–4). `habitats` zawiera niepowtarzające się pary
biomu i dodatniej wagi. W obrębie biomu szansa wyboru gatunku to jego waga
podzielona przez sumę wag. Okonie występują wyłącznie w jeziorach, a śledzie w oceanie.
Plaża i uroczysko są wyłączone z tej puli. Po losowaniu gra
sprawdza podłoże, prześwit, możliwość wykonania kroku i odległość od gracza
i innych grup. W pobliżu gracza może przebywać do 12 zwierząt lądowych
i do 10 ryb. Świetliki mają osobne miejsca lotu w uroczysku.

`hp` określa zdrowie osobnika (1–255), a `loot` to niepusta lista par
`(przedmiot, liczba sztuk)`. Każdy materiał może wystąpić raz w ilości od 1
do 64 sztuk. Gra rezerwuje miejsce na wszystkie stosy przed usunięciem
zwierzęcia. Walidator przyjmuje następujące materiały.

| Grupa | Identyfikatory |
|---|---|
| Mięso | `FoxMeat`, `BoarMeat`, `HareMeat`, `Venison`, `ChamoisMeat`, `PheasantMeat`, `WolfMeat`, `BearMeat` |
| Skóry i futra | `BoarHide`, `DeerHide`, `ChamoisHide`, `FoxPelt`, `HarePelt`, `WolfPelt`, `BearHide` |
| Ryby | `RawPerch`, `RawHerring`, `Scales` |
| Pozostałe | `Bone`, `Tusk`, `Horn`, `Antler`, `Feather` |

Dzik, kozica, wilk i niedźwiedź wymagają `damage` od 1 do 10 i `charge_speed`
od `speed` do 6 bloków/s. Dla pozostałych gatunków oba te pola są zerowe
i można je pominąć. `alert` określa podstawowy zasięg wykrywania.
Spokojne zwierzę lądowe wykrywa skradającego się gracza z tyłu z 24% tego
dystansu w spoczynku lub 32% w ruchu. Z przodu zachowuje pełny zasięg.
Minimalny promień wynosi 1,9 bloku. Przeszkody przerywają widoczność.
Wilki i niedźwiedzie przez 3,2 s pamiętają ostatnie widoczne miejsce.
Oba gatunki wymagają sekcji `hunt`. Pole `range` określa odległość rozpoczęcia
szarży (od 1,4 do 4 bloków, najwyżej `alert`). `windup` wyznacza czas ostrzeżenia
(3–15), a `recovery` czas odpoczynku po ataku (5–60). Oba czasy podaje się
w krokach symulacji po 0,1 s. Pozostałe gatunki pomijają tę sekcję.
Każdy gatunek wymaga `combat_xp` od 1 do 100.
Za pokonanie zwierzęcia trening i XP naliczają się raz,
po udanym rozrzuceniu łupów w przetrwaniu. Sprawdź zmiany przez
`cargo test --locked life::`.

## Obrażenia narzędzi

W `tools.ron` pola `basic_damage` i `damage` określają siłę trafienia prostego
i kamiennego narzędzia w zakresie 1–100. Wersja kamienna musi zadawać co najmniej
tyle obrażeń co prosta. `swing_seconds` określa odstęp między atakami w sekundach
(0,1–3). `Stats::attack` dolicza premie dla walki, warsztatu i karty w plecaku.

## Zużycie zapasów

W `survival.ron` pierwsza liczba pary dotyczy sytości, druga nawodnienia.
`idle_minutes` określa czas od pełnego do pustego paska w minutach.
`per_stamina` nalicza koszt za wydaną energię. `per_mana` i `per_hp`
naliczają go za faktycznie zregenerowane punkty. `heal_interval` i
`hunger_interval` są w sekundach. Czas musi mieścić się w zakresie 1–3600.
Wartości uzupełnień i kosztów wynoszą maksymalnie 100. Pieczeń, pieczona
ryba i prowiant mogą przywracać zero nawodnienia. Pole `drink` dotyczy
zarówno picia ze źródła, jak i z bukłaka.

Współczynnik `sleep_rate` ma zakres 0–1. Wartość 0,18 oznacza, że w czasie
snu postać zużywa 18% zapasów potrzebnych w tym samym czasie bez ruchu.
Przy śnie od 18:00 do 07:00 koszt wynosi 7,8 sytości i 11,7 wody.
Oba paski muszą pozostać dodatnie. Pole `sun` przechowuje numer dnia
`day` od 1, czas `seconds` od północy w przedziale [0, 1440) oraz
`moving`. Jedna sekunda symulacji odpowiada minucie na zegarze gry.
Data, pora roku i tempo wzrostu lasu wynikają z dnia. Rok ma 12 miesięcy
po 7 dni. Pierwszy dzień to 1 marca roku 1.

Plik `seasons.ron` zawiera ustawienia wiosny, lata, jesieni i zimy.
Pole `sunrise` określa minutę wschodu słońca w pierwszym dniu każdej pory
roku (240–420). Zachód następuje tyle samo minut przed północą.
Pole `foliage` zawiera trzy współczynniki barwy roślin w liniowym RGB
i siłę szronu (wszystkie w przedziale 0–1). Godziny i kolory zmieniają
się stopniowo. Mnożnik `growth` (0,25–3) działa przez cały sezon na drzewa,
krzewy owocowe i uprawy. Zmiana mnożnika zachowuje dotychczasowy postęp wzrostu.

## Obozowisko

W `camp.ron` lista `recipes` zawiera od czterech do ośmiu przepisów po 1–3 składniki.
Każdy wytwarza jeden przedmiot. Wymaganie `Stone` obejmuje wszystkie skały,
`Leaves` wszystkie liście, a `Hide` również skóry dzika, jelenia i kozicy.
Pole `fuel` zawiera pary przedmiotu i czasu palenia w sekundach. Pojemność
`capacity` może wynosić od 1 do 3600 s. Czas pieczenia i czas palenia
pojedynczej sztuki opału muszą być dodatnie i mieścić się w pojemności.

Opcjonalne pole `hearths` w zapisie 1.0 przechowuje tylko paleniska z opałem
lub jedzeniem, maksymalnie 256. Każde ma unikalną kanoniczną pozycję,
liczbę sekund opału i opcjonalnie surowy składnik z postępem od 0 do 1.
Wartość 1 oznacza danie gotowe do odbioru. Zmiana czasu pieczenia nie
unieważnia wcześniejszych zapisów.

## Zmiana definicji

1. Sprawdź typ deserializowany w odpowiednim module. Przykładowo
   `(Wood, 1, Planks, 4)` zużywa jedną kłodę i daje cztery deski. Obie
   liczby muszą być dodatnie, a oba rodzaje przedmiotów muszą tworzyć stosy.
   Skróty C/V odnoszą się do desek i cegieł. Sprawdź też indeksy `RECIPE_PAGES` w
   `src/menu/inventory/sidebar.rs`. Pierwszych pięć receptur dotyczy materiałów,
   a kolejnych pięć dotyczy części narzędzi.
2. Przy dodawaniu wariantu wyliczenia zaktualizuj powiązane listy i testy.
   W `tools.ron` kolejność musi odpowiadać `Block::tool_index()`. Dla czarów
   sprawdź `Spell::unlocked`, czas odnowienia i efekty w `src/magic.rs`.
   Wszystkie wymagania muszą być spełnione jednocześnie. Wartości `intellect`
   i `magic` muszą mieścić się w zakresie 1–20. Leczenie korzysta także
   z `Stats::heal` w `src/game/progression.rs`.
3. Klucz nazwy dodaj w obu plikach `assets/i18n/{pl,en}.ron`. Jeśli zmieniasz
   koszt, poziom lub statystyki, sprawdź [przewodnik gracza](rozgrywka.md).
4. Uruchom `python3 tools/dev.py check`. Zmniejszenie limitu HP lub trwałości
   narzędzia może unieważnić istniejący zapis. Sprawdź odczyt na kopii świata.

## Nowy plik

Użyj `crate::data::load_ron::<T>("plik.ron")`. Ścieżka jest względna wobec
`assets/data/`. Loader odrzuca m.in. `..`, ścieżki bezwzględne i dowiązania
prowadzące poza katalog po rozwiązaniu ścieżki. `paths::read_config` ogranicza
odczyt do 1 MiB i wymaga UTF-8. Błędy odczytu i składni RON zawierają ścieżkę.
Po deserializacji sprawdź zakresy wartości, kompletność i unikalność wymaganych
wariantów. Dodaj testy zarówno dla poprawnego katalogu, jak i błędnych danych.

## Format świata 1.0

Pliki w `saves-v1.0` mają pole RON `version: "1.0"`. To identyfikator
tekstowy. Gra odrzuca inne wersje i nie przelicza ich zawartości.
Świat zawiera ziarno, ustawienia i zmiany względem jednego generatora.
Po zmianie rzeźby terenu podnieś również wersję pamięci podręcznej siatek
w `src/streaming/cache.rs`.

Opcjonalne pole `shared` włącza udostępnianie LAN. Brak pola oznacza prywatny
świat. Mapa `guests` przechowuje do 128 profili gości, indeksowanych przez
niezerowe identyfikatory `u64`. Każdy profil zawiera `stats`, `eye`, `player`,
`navigation` i `explored`. Tryb i ziarno muszą odpowiadać światu.
Listy `drops` i `crops` gościa są puste, bo ich wspólna zawartość występuje
tylko raz w głównym `stats`. Po zmianie terenu zablokowana pozycja gościa
powoduje przeniesienie do punktu startowego przy kolejnym wejściu.

Prywatny świat bez profili pomija oba pola. Identyfikator klienta
pozostaje w osobnym pliku `lan-id`.

Suma XP jest typu `u64`. Po `n` awansach próg łączny wynosi
`25 * n * (n + 7) / 2`. Następny awans kosztuje `100 + 25 * n` XP.
Wymagane pole `stats.needs` zawiera sytość, nawodnienie oraz postępy
do następnego leczenia i obrażeń z wyczerpania zapasów.

`Bedrock` powstaje na Y = −256. Gra odrzuca ten blok w stosach i edycjach.
Spotkania ze zwierzętami są tymczasowe. Pole `forest.berries` przechowuje
pozostały czas wzrostu w sekundach przy wiosennym tempie.
Pole `navigation` zawiera współrzędne domu
(`home`, XYZ paleniska), flagi (`flag`, XZ) i ostatniej śmierci (`grave`, XYZ).
Współrzędne muszą należeć do podstawowego
obszaru świata. Przy wczytywaniu gra sprawdza też, czy dom wskazuje palenisko.
Wysokość miejsca śmierci jest ograniczona do zakresu od `MIN_Y` do `MAX_Y + 4`.

Po zmianach w generatorze lub zapisie uruchom testy obu modułów.

```sh
cargo test --locked game::
cargo test --locked world::
```
