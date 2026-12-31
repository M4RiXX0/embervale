# Dane gry i balans

Definicje w `assets/data/` zawierają parametry i klucze tłumaczeń.
Rust określa zachowanie i sprawdza poprawność danych. Każdy z obecnych
katalogów jest wczytywany przy pierwszym użyciu i przechowywany w `OnceLock`.
Po edycji RON uruchom grę ponownie. Niepoprawny katalog może przerwać start
lub pierwsze użycie mechaniki.

| Plik w `assets/data/` | Zawartość | Gdzie sprawdzić reguły |
| --- | --- | --- |
| `wildlife.ron` | Gatunki, ruch, siedliska, HP i łupy | `src/life/wildlife.rs`, `src/life/wildlife/hunting.rs` |
| `recipes.ron` | Składnik, liczba sztuk, produkt, liczba sztuk | `src/pack.rs`, `src/menu/inventory.rs` |
| `spells.ron` | Identyfikator, klucz nazwy, koszt many, poziom, Intelekt, Magia i kolor | `src/magic.rs`, `src/magic/wheel.rs` |
| `races.ron` | HP i MP na start i przy awansie, palety postaci | `src/avatar.rs`, `src/game/progression.rs` |
| `gear_layers.ron` | Warstwy pancerza, koszty, lina i ochrona | `src/game/gear.rs` |
| `tools.ron` | Narzędzia, odpowiadające im głowice i trwałość | `src/game.rs`, `src/pack.rs` |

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
do 64 sztuk. Dozwolone identyfikatory to `RawMeat`, `Hide`, `Bone`, `Fur`,
`Tusk`, `Horn`, `RawFish` i `Scales`. Gra rezerwuje miejsce na wszystkie stosy
przed usunięciem zwierzęcia. Sprawdź zmiany przez `cargo test --locked hunting`.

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

Obie flagi generatora domyślnie mają wartość `false`. Brak `biomes` w dawnym
zapisie oznacza świat bez wody. `biomes:true` bez `ranges` odtwarza pierwszą
wersję biomów. Nowy świat ma `biomes:true,ranges:true`. Gra odrzuca
`ranges:true` przy wyłączonych biomach. Nie zmieniaj flag ręcznie, ponieważ
zapis zawiera tylko zmiany w stosunku do wygenerowanego terenu.
Wersja generatora wchodzi do kluczy pamięci podręcznej i kopii dla zadań
budujących siatki. Spotkania ze zwierzętami są tymczasowe.
Czas odrastania owoców jest częścią `Forest` w `src/world/trees.rs`. Brak pola `berries` oznacza pustą mapę.
Sprawdź oba przypadki po zmianach w generatorze lub zapisie.

```sh
cargo test --locked old_world_without_biome_fields
cargo test --locked biome_save_without_ranges
cargo test --locked berry_harvest_persists
```
