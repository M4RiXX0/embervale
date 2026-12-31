# Wbudowane shadery i ustawienia grafiki

Embervale korzysta z własnych rozszerzeń materiałów Bevy i shaderów WGSL. Nie wymaga
zewnętrznych shader packów. Ustawienia grafiki zapisują wybrany wygląd, a parametry
materiałów są aktualizowane dopiero po zastosowaniu zmian.

## Wyświetlanie

W sekcji **Grafika → Obraz i wydajność** wybierz okno, pełny ekran bez ramek (rozdzielczość
pulpitu) lub pełny ekran wyłączny (tryby monitora głównego lub wykrytego zastępczo).
Wybierz rozdzielczość przyciskami −/+ i kliknij **Zastosuj**. **Alt+Enter** przełącza
okno i pełny ekran bez ramek. Gdy zapisany tryb wyłączny jest niedostępny, gra
używa trybu bez ramek. W sekcji **Styl shaderów** wybierz Naturalny, Vibrant lub Filmowy.
Osobno ustawisz chmury i bloom. Opcje są częścią wbudowanego renderera, nie zewnętrznym
pakietem shaderów. Dla słabszych komputerów wybierz Wydajność, wyłącz bloom i cienie
oraz ogranicz zasięg widoku.

### Limit FPS

Domyślnie `fps_limit` wynosi 0 (bez limitu). Ustawienia obsługują też 30, 40,
45, 60, 75, 90, 120, 144, 165 i 240 FPS. Limit działa w grze i podczas testów
graficznych. Synchronizacja pionowa ma osobny przełącznik. W zwykłym menu
pętla okna reaguje na zdarzenia i zwalnia podczas bezczynności. Ładowanie
działa w trybie ciągłym.

## Style obrazu

- **Naturalny** — neutralna saturacja i kontrast, bez dodatkowego ocieplenia.
- **Vibrant** (domyślny) — mocniejsza saturacja, lekko podniesiony kontrast i cieplejsze światło.
- **Filmowy** — bardziej stonowane kolory, wyższy kontrast i cieplejsze światło.

Styl jest przekazywany do shaderów terenu i nieba przez uniformy `visuals`. Nie tworzy
nowych materiałów dla każdego chunka i nie wymaga przebudowy geometrii.

## Niezależne efekty

- **Chmury** są częścią własnego shadera nieba i pozostają widoczne niezależnie
  od wybranego filtrowania cieni. Ich pokrycie można regulować w zakresie 0–100%.
- **Filtrowanie cieni** wybiera sprzętowe filtrowanie 2×2 albo filtrowanie Gaussian.
  Obie opcje używają tego samego nieba.
- **Mgła dystansowa** ma osobny przełącznik. Narasta od 78% do 96% zasięgu widoku.
- **Bloom** jest niezależny od nieba, mgły i jakości obrazu.
- **Jakość obrazu** steruje MSAA i rozdzielczością map cieni. **Cienie** można wyłączyć
  niezależnie.

| Profil | MSAA | Kaskady cieni | Mapa cieni | Maks. zasięg cieni |
| --- | --- | --- | --- | --- |
| Wydajność (domyślny) | wyłączone | 2 | 1024 px | 72 bloki |
| Jakość | 4× | 4 | 2048 px | 100 bloków |

Zasięg cieni ogranicza też zasięg terenu. W profilu Wydajność szerokie pole
widzenia zmniejsza zasięg cieni do około 40 bloków przy 100°. Obliczenia
znajdują się w `src/lighting.rs::cascades`. W `graphics.ron` pole `light_fx`
oznacza filtr sprzętowy (`true`) albo Gaussian (`false`).

## Renderowanie terenu

- Generator oblicza ciągłą wysokość terenu przed zaokrągleniem do bloków.
  Na stokach porównuje ją z sąsiednimi kolumnami, żeby na stromych krawędziach
  odsłonić skały i ograniczyć grubość śniegu. Układ warstw geologicznych
  jest wspólny dla obu poziomów szczegółowości, kolizji i mapy.
- Chunki mają rozmiar 16 × 16, a promień widoku wynosi 2–24 chunki (domyślnie 8 przy braku ustawień).
  Renderer pomija odległe narożniki
  kwadratu, zachowując zapas na ruch w obrębie chunka. Kolory są pakowane
  do RGBA8, a indeksy do 16 bitów, jeśli pozwala na to liczba wierzchołków.
  Siatki powstają w tle (`AsyncComputeTaskPool`), zaczynając od najbliższych,
  i są współdzielone między kopiami tego samego fragmentu w pętli. Zadanie
  otrzymuje ziarno, parametry i zmiany w obszarze 18 × 18 (z marginesem na AO).
  Po edycji stara siatka pozostaje do podmiany. Nieaktualne wyniki są odrzucane.
  F3 pokazuje osobno liczbę siatek i liczbę instancji w kadrze po odrzuceniu przez kamerę.
  Do cieni mogą być potrzebne również obiekty poza widokiem. F3 szacuje rozmiar atrybutów wierzchołków i indeksów unikalnych siatek,
  nie całkowite użycie RAM ani VRAM.
- Po edycji przebudowują się tylko dotknięte chunki i sąsiedzi na granicy.
- Kolizje prostopadłościanu gracza, grawitacja i skok, powrót po upadku poza mapę.
- Ręce i ciało widać z kamery gracza. Osobna kamera ortograficzna renderuje podgląd postaci w menu.
- Bloki mają 32 × 32 px, a przedmioty, postacie i moby 64 × 64 px.
  [Opis tekstur](zasoby.md) wyjaśnia podmianę PNG. Z bliska pozostają ostre piksele,
  w oddali gra płynnie miesza pięć poziomów szczegółowości atlasu.
  W pełni oświetlone sąsiadujące ściany z tym samym kafelkiem łączą się
  w prostokąty do 4 × 4 bloków. Tekstura powtarza się co blok. Narożniki
  z cieniowaniem zachowują indywidualne wierzchołki.
- Trawa ma kolorowy wierzch i osobną nakładkę boków. Spód to ziemia.
  Odcień w narożniku zależy od czterech sąsiednich kolumn. Ta sama reguła
  obowiązuje na granicy chunków i przy zawijaniu świata.
- Zwierzęta korzystają z gotowych póz współdzielonych przez osobniki gatunku.
  Symulacja rezerwuje kolejne pola 10 razy na sekundę. Renderer interpoluje
  położenie i obrót w każdej klatce, także gdy w jednym kroku symulacji
  zwierzę kończy jeden odcinek i zmienia kierunek.
- Drewno ma osobne tekstury kory i przekroju. Liście korzystają z maski alfa, a z bliska widać ukośne gałązki.
- Voxelowe ambient occlusion na narożnikach, również na granicach chunków.
- HDR, światło nieba i odbicie od gruntu liczone w shaderze, ciepłe światło niskiego słońca.
- Na dalekich siatkach gra pomija naturalne kępy trawy, patyki i otoczaki.
  Boczne gałęzie łączy z koroną drzewa i pomija zacienienie narożników,
  aby łączyć więcej ścian. Zmiany gracza są zachowywane w obu profilach.
- W obu profilach teren korzysta z `assets/shaders/terrain.wgsl`. Shader liczy rozproszone oświetlenie
  jednego słońca i nieba bez przeglądania list lokalnych świateł. Zachowuje wycięcia
  roślinności, cieniowanie narożników, mgłę i cienie zgodne z ustawieniami.

Słońce to dysk renderowany przez shader nieba, powiązany z tym samym światłem
kierunkowym, które oświetla teren. Nie jest obiektem z kolizją ani symulacją
astronomiczną. Dysk jest celowo powiększony do testów, ekspozycja jest rozjaśniona
dla czytelności tekstur. Ruch obejmuje tylko dzień i zatrzymuje się przed horyzontem.
Nie ma jeszcze nocy, księżyca ani gwiazd.

## Woda i biomy

`src/world/biomes.rs` wyznacza ukształtowanie terenu, roślinność i barwy trawy.
`src/world/water.rs` oblicza głębokość oraz buduje osobną siatkę tafli na Y = 0.
Przezroczysty materiał używa `assets/shaders/water.wgsl`. Woda pod mostem może
pozostać dostępna dla pływaka, nawet kiedy nad nim nie widać tafli.
`src/streaming.rs` przekazuje wynik budowania wody razem z terenem.

Przy zanurzeniu kamery `graphics::underwater` ustawia mgłę od 0 do 14 bloków.
Po wynurzeniu wraca ustawienie gracza. Sprawdź brzeg, widok pod wodą i mapę
w jednym przebiegu.

```sh
python3 tools/dev.py smoke lake dive map --release --shot
```

## Punkty rozszerzeń

`src/graphics.rs` przechowuje trwałe ustawienia i mapowanie stylów na uniformy.
`src/lighting.rs` buduje materiał nieba, a `src/main.rs` materiał terenu.
`assets/shaders/sky.wgsl` i `assets/shaders/terrain.wgsl` są miejscami na kolejne
efekty. `terrain_depth.wgsl` pozostaje shaderem prepassu alfa i nie musi powtarzać
kolorowania fragmentów.

[Procedury pomiarów i testy widoków](wydajnosc.md)
