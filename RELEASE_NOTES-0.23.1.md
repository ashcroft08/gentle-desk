What's new in 0.23.1
- **Files tree loads again.** The project file tree (Cambios › Archivos) no longer stalls on "Leyendo archivos..." in workspaces with large ignored folders: the ignored-dotfiles pass skips dependency and build directories instead of walking every ignored file. Local `.env`-style dotfiles still appear as in 0.23.0.

Novedades en 0.23.1
- **El árbol de archivos vuelve a cargar.** El árbol de archivos del proyecto (Cambios › Archivos) ya no se queda en "Leyendo archivos..." en workspaces con carpetas ignoradas grandes: la pasada de dotfiles ignorados saltea los directorios de dependencias y build en vez de recorrer cada archivo ignorado. Los dotfiles locales tipo `.env` siguen apareciendo igual que en 0.23.0.
