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
