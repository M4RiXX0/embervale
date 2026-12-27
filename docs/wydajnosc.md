# Pomiary wydajności

Komendy uruchamiaj w głównym katalogu projektu.

## Pomiar odczytów świata

`cargo test --locked --release local_read_benchmark -- --ignored --nocapture`
wykonuje pięć serii po 320 000 odczytów. Wiersze `local_reads` zawierają liczbę
niepustych bloków i czas w mikrosekundach. Porównuj mediany przy takim samym wyniku,
bez równoległej kompilacji. To pomiar CPU, nie FPS. Pamięć podręczna dotyczy
wyłącznie naturalnych kolumn; zmiany gracza zawsze mają pierwszeństwo.

## Pomiar siatek terenu

`cargo test --locked --release compare_sizes -- --ignored --nocapture`
porównuje ten sam obszar 128 × 128 dla trzech ziaren i dwóch rozmiarów chunka.
Porównuj mediany `full16_us` i `edit16_us` dla używanego w grze rozmiaru 16.
Liczba wierzchołków nie obejmuje indeksów ani pamięci atlasu. FPS sprawdzaj
osobno, z tym samym widokiem, rozdzielczością, profilem i zasięgiem cieni.

### Porównanie cache terenu (27.12.2026)

Punkt odniesienia: `9520ec6` (po scaleniu `main`, przed zmniejszeniem cache).
Na jednej maszynie uruchomiono gotowe binaria testowe release w kolejności
A–B–B–A, cztery razy, z filtrami `compare_sizes local_read_benchmark` oraz
`--ignored --nocapture --test-threads=1`. Mediany w µs:

| Pomiar CPU | Próbek na wersję | Przed | Po |
| --- | ---: | ---: | ---: |
| Siatki 128 × 128, chunk 16 | 96 | 9856,5 | 9684,5 |
| Przebudowa po edycji, chunk 16 | 96 | 192 | 187 |
| 320 000 odczytów | 40 | 5236,5 | 5150,5 |

Obie wersje: 181 848, 156 756 i 118 248 wierzchołków dla ziaren 123, 456 i 789;
166 300 niepustych odczytów. Różnice czasów są małe i nie mierzą zmiany FPS.

### Maski cieniowania i ponowne użycie tablicy ścian (27.12.2026)

Punkt odniesienia: `287403a`. Ponownie zmierzono obie wersje release na tej
samej maszynie, bez równoległej kompilacji. Cztery serie A–B–B–A testu
`compare_sizes --ignored --nocapture --test-threads=1` dały po 96 próbek na
wersję. Mediany dla chunków 16 × 16 używanych w grze:

| Pomiar CPU | Przed (µs) | Po (µs) | Skrócenie czasu |
| --- | ---: | ---: | ---: |
| Siatki obszaru 128 × 128 | 10 777,5 | 7 973,5 | 26,0% |
| Przebudowa po edycji | 209 | 156 | 25,4% |

To czasy budowania siatek, nie FPS ani czas ładowania całego świata. Porównuj
wersje w obrębie jednej serii, bo czasy bazowe różnią się między sesjami.
Maska zajmuje 56 bajtów na kolumnę z marginesem (18 × 18 kolumn na chunk).
Wątek zachowuje tablicę wyszukiwania ścian i czyści tylko użyte wpisy.

## Pomiar renderowania

Po kompilacji release skopiuj `graphics.ron` do osobnego `test_dir` i uruchom:

```sh
EMBERVALE_DATA="$test_dir" target/release/embervale --smoke-test --fixed-view
```

Opcjonalnie `BLOCKCRAFT_SCREENSHOT="$test_dir/view.png"` wymusza stałą kamerę
i zleca zrzut po pomiarze. Sprawdź, czy obie liczby w `meshes`
są równe i czy nie ma błędów kompilacji WGSL. Porównuj naprzemiennie obie wersje
z tym samym profilem. `Frame ms` podaje medianę, p95 i maksimum ze 120 odstępów
między aktualizacjami, a nie czas pracy samego GPU. `Over 60 FPS budget` liczy
odstępy dłuższe niż 1000/60 ms; nie mierzy czasu prezentacji na monitorze.
`Mesh buffers` to suma bajtów wierzchołków i indeksów unikalnych siatek, nie VRAM.
Przy testach generatora v12 używaj nowego katalogu `saves-v12`. Nie przenoś do niego
starych edycji terenu. Przy testach LOD sprawdzaj obie strony szwu: najbliższa kopia
decyduje o szczegółach, z progami 7 i 9 chunków liczonymi między krawędziami.
Atlas musi zachować podzielność szerokości pojedynczego pola przez 16 (pięć poziomów).
Po dodaniu lokalnych świateł, sond, innej mgły lub zmianie parametrów materiału
sprawdź też założenia shadera `assets/terrain.wgsl` względem `StandardMaterial`.
`assets/terrain_depth.wgsl` obsługuje przebieg głębi i cienie chunków: zakłada
białą bazę, nieprzekształcone UV atlasu i próg alfa 0,5 jak w przebiegu koloru.
Po zmianie materiału lub dodaniu prepassu normalnych albo wektorów ruchu
zaktualizuj również ten shader. Porównaj cienie gałązek w `--fixed-view --grove-view`
oraz krajobraz w `--fixed-view` dla obu wartości `light_fx` z włączonymi cieniami.

Dodaj `--profile-render` do `--smoke-test`, aby zebrać diagnostykę przebiegów Bevy
(`elapsed_cpu`, a na obsługiwanym GPU również `elapsed_gpu`, w ms). Nie sumuj
nakładających się przebiegów. Do porównania FPS wyłącz profiler. `camera chunks`
liczy instancje terenu z listy `VisibleEntities` głównej kamery, nie wywołania GPU.
Warianty stałego ujęcia: `--grove-view`, `--sun-view`. Sprawdź obie wartości
`light_fx` w testowym katalogu. Po `tools/art.py` uruchom `python3 tools/woodland.py`
(Pillow), aby odtworzyć paletę lasu, gałązki i mapę gęstości chmur.
