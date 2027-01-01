# Dane gry i balans

Definicje w `assets/data/` zawierają parametry i klucze tłumaczeń.
Rust określa zachowanie i sprawdza poprawność danych. Każdy z obecnych
katalogów jest wczytywany przy pierwszym użyciu i przechowywany w `OnceLock`.
Po edycji RON uruchom grę ponownie. Niepoprawny katalog może przerwać start
lub pierwsze użycie mechaniki.

| Plik w `assets/data/` | Zawartość | Gdzie sprawdzić reguły |
| --- | --- | --- |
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
Plaża, uroczysko i świat sprzed biomów są wyłączone z tej puli. Po losowaniu gra
sprawdza podłoże, prześwit, możliwość wykonania kroku i odległość od gracza
i innych grup. W pobliżu gracza może przebywać do 12 zwierząt lądowych
i do 10 ryb. Świetliki mają osobne miejsca lotu w uroczysku.

`hp` określa zdrowie osobnika (1–255), a `loot` to niepusta lista par
`(przedmiot, liczba sztuk)`. Każdy materiał może wystąpić raz w ilości od 1
do 64 sztuk. Gra rezerwuje miejsce na wszystkie stosy przed usunięciem
zwierzęcia. Walidator przyjmuje następujące materiały.

| Grupa | Identyfikatory |
|---|---|
| Mięso | `FoxMeat`, `BoarMeat`, `HareMeat`, `Venison`, `ChamoisMeat`, `PheasantMeat` |
| Skóry i futra | `BoarHide`, `DeerHide`, `ChamoisHide`, `FoxPelt`, `HarePelt` |
| Ryby | `RawPerch`, `RawHerring`, `Scales` |
| Pozostałe | `Bone`, `Tusk`, `Horn`, `Antler`, `Feather` |
| Zachowane dla starszych danych | `RawMeat`, `Hide`, `Fur`, `RawFish` |

Dzik i kozica wymagają `damage` od 1 do 10 oraz `charge_speed` od `speed`
do 6 bloków/s. U pozostałych gatunków oba te pola są zerowe i można je pominąć.
Każdy gatunek wymaga `combat_xp` od 1 do 100. Dzik inicjuje szarżę w zasięgu
`alert`. Oba gatunki mogą odpowiedzieć szarżą na pierwszy cios.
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
Przy pełnej nocy od 18:00 do 07:00 koszt wynosi 7,8 sytości i 11,7 wody.
Oba paski muszą pozostać dodatnie. Pole `sun` zapisu v18 pamięta kąt w
radianach i stan zegara. Nowy świat zaczyna z uruchomionym zegarem.

## Obozowisko

W `camp.ron` lista `recipes` zawiera do czterech przepisów po 1–3 składniki.
Każdy wytwarza jeden przedmiot. Wymaganie `Stone` obejmuje wszystkie skały,
`Leaves` wszystkie liście, a `Hide` również skóry dzika, jelenia i kozicy.
Pole `fuel` zawiera pary przedmiotu i czasu palenia w sekundach. Pojemność
`capacity` może wynosić od 1 do 3600 s. Czas pieczenia i czas palenia
pojedynczej sztuki opału muszą być dodatnie i mieścić się w pojemności.

Opcjonalne pole `hearths` w zapisie v18 przechowuje tylko paleniska z opałem
lub jedzeniem, maksymalnie 256. Każde ma unikalną kanoniczną pozycję,
liczbę sekund opału i opcjonalnie surowy składnik z postępem od 0 do 1.
Wartość 1 oznacza danie gotowe do odbioru. Zmiana czasu pieczenia nie
unieważnia wcześniejszych zapisów. Starsze v18 bez tego pola działają nadal.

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

## Zgodność świata v18

Opcjonalne pole `shared` włącza udostępnianie LAN. Brak pola oznacza prywatny
świat. Mapa `guests` przechowuje do 128 profili gości, indeksowanych przez
niezerowe identyfikatory `u64`. Każdy profil zawiera `stats`, `eye`, `player`,
`navigation` i `explored`. Tryb i ziarno muszą odpowiadać światu.
Listy `drops` i `crops` gościa są puste, bo ich wspólna zawartość występuje
tylko raz w głównym `stats`. Po zmianie terenu zablokowana pozycja gościa
powoduje przeniesienie do punktu startowego przy kolejnym wejściu.

Prywatny świat bez profili pomija oba pola. Starsze programy z walidacją
`deny_unknown_fields` nie odczytają plików zawierających te pola. Zachowaj
kopię przed otwarciem świata w nowszej wersji. Identyfikator klienta jest
przechowywany poza światem w pliku `lan-id` w katalogu danych.

Nowe zapisy mają `scaling_xp: true` i przechowują sumę XP jako `u64`.
Przy braku flagi gra przelicza dawną sumę XP z progów po 100 punktów.
Zachowuje poziom oraz udział wypełnienia paska zaokrąglony w dół do pełnego XP.
Po `n` awansach próg łączny wynosi `25 * n * (n + 7) / 2`. Następny
awans kosztuje `100 + 25 * n` XP. Gra przelicza postęp przed walidacją
punktów rozwoju i zaklęć.

Pole `stats.needs` zawiera sytość, nawodnienie oraz postępy do następnego
leczenia i obrażeń z wyczerpania zapasów. Brak tego pola w starszym zapisie v18
oznacza pełne paski. W światach bez biomów mechanika jest wyłączona.

Pominięta flaga generatora ma wartość `false`. Gra akceptuje sześć kombinacji.

| `biomes` | `ranges` | `highlands` | `wide_biomes` | `lush_meadows` | Odtwarzany teren |
|---|---|---|---|---|---|
| false | false | false | false | false | Dawny świat bez wody |
| true | false | false | false | false | Pierwsza wersja biomów |
| true | true | false | false | false | Pierwsze pasma górskie i pełne podziemia |
| true | true | true | false | false | Polany, góry do Y = 400, jaskinie i skała macierzysta |
| true | true | true | true | false | Większe obszary lasów i łąk |
| true | true | true | true | true | Łany trawy i kwiatów na łąkach, więcej krzewów w lasach |

Nowy świat ma włączonych wszystkich pięć flag. Nie zmieniaj ich ręcznie,
ponieważ zapis przechowuje tylko różnice względem wygenerowanego terenu.
`Bedrock` powstaje na Y = −256. Gra odrzuca ten blok w stosach i edycjach.
Wersja generatora wchodzi do kluczy pamięci podręcznej i kopii dla zadań
budujących siatki. Spotkania ze zwierzętami są tymczasowe.
Czas odrastania owoców jest częścią `Forest` w `src/world/trees.rs`. Brak pola `berries` oznacza pustą mapę.
Opcjonalne pole `navigation` zapisu v18 zawiera współrzędne domu
(`home`, XYZ paleniska), flagi (`flag`, XZ) i ostatniej śmierci (`grave`, XYZ).
Brak pola oznacza puste znaczniki. Współrzędne muszą należeć do podstawowego
obszaru świata. Przy wczytywaniu gra sprawdza też, czy dom wskazuje palenisko.
Wysokość miejsca śmierci jest ograniczona do zakresu od `MIN_Y` do `MAX_Y + 4`.

Po zmianach w generatorze lub zapisie sprawdź każdy wariant.

```sh
cargo test --locked old_world_without_biome_fields
cargo test --locked hearth_roundtrip
cargo test --locked navigation::
cargo test --locked biome_save_without_ranges
cargo test --locked ranges_save_without_highlands
cargo test --locked old_highlands_preserve_climate
cargo test --locked broad_climate -- --nocapture
cargo test --locked bedrock
cargo test --locked berry_harvest_persists
```
