# file-icons-and-previews: built-in file type icons, chat document links, media preview and panel behavior

## Specs

- S1: "arregla estos bugs y lo de hacer ancho si debe existir en lo nuevo que se realizo" / "al dar clic al panel lateral solo me abre pero no me cierra al volverle dar clic deberia permitir eso" / "no puedo abrir pdf o algunos otros documentos seria posible lograr que se abran en la misma app?" / "si abro un documento y le doy al boton para ocultar el panel solo deberia ocultarse archivos y cambios pero el documento podria seguirlo viendo".
- S2: "en el chat cuando nombra documentos o direcciones son cliqueables y se pueden abrir si son documentos es confuso porque hay rutas que las marca como cliqueables pero no hacen nada".
- S3: "lo que te dije de los iconos en archivos como en vs code cuando instalas una extension para eso podemos hacer aqui?" / "EL DISEÑO DE LOS ICONOS LOS HICISTE TU ... MEJORA EL DISEÑO TOMA CAPTURA DE COMO SE VEN Y ANALIZA PARA MEJORARLOS".
- S4: "que al abrir el documento en el headder en vez del icono de una hoja este los iconos que manejamos o que creamos propios".
- S5: "a las imagenes no puedo hacerle zoom"; "hay forma de configurar para hacer zoom en pdf e imagenes con el mouse aparte de los botones?" / "osea con el mousepad para laptops"; "cuando hago zoom no puedo desplazarme en el pdf"; "a las imagenes no puedo hacerle zoom".

## Tasks

- T1 (S1): panel toggles with active rail view, file preview survives panel hide, resizable `.lateral-drawer` wrapper, thread max 900 / 70% cap.
- T2 (S2): root documents clickable, `:line` stripped, workspace docs open in preview drawer, external paths open OS.
- T3 (S3-S4): compact built-in `FileIcon` map for extensions/names, image glyph, solid readable tiles, used in tree and FileDrawer header; collapse-all folders button.
- T4 (S5): zoom controls + Ctrl+wheel/trackpad pinch for images/PDF, PDF scroll fix; checks.

## Log

- L1: implemented panel toggle semantics and `.lateral-drawer` CSS wrapper; resizer now inside wrapper at `left: -4px`; thread max raised 560→900 in `layout/panels.ts` and `app_config/layout.rs`.
- L2: chat links open workspace docs via callback chain into `shell.openInPanel`; `filePathOf` accepts bare known documents; `pathWithoutLocation` strips `:line`; external paths still use `open_path`.
- L3: `FileIcon.svelte` + `FileIcon.test.ts`; solid colored badges (`TS`, `JS`, `{}`, `MD`, `RS`, `<>`, `PDF`, `DOC`, etc.), picture glyph for images, generic fallback; used in `ChangesTree` (15px) and `FileDrawer` header; changed colors to high-contrast solid tiles after live screenshot review.
- L4: observed checks — `npm run check` and `npm run lint` 0; FilePreview/FileIcon/ChangesExplorer/ChangesApp/file-links/App.tabs suites passing (7+11+... tests); `cargo test -p gentle-desk-app --test workspace_files` 5 passed incl. media Range/CORS.
