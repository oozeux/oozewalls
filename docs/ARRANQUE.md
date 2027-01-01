# Animación de arranque

`oozewalls restore` hace entrar cada fondo desde negro con la transición configurada y termina cuando la animación acaba.

- `--transition K` y `--transition-duration MS` cambian la animación solo para esa llamada.
- `--no-transition` aplica el fondo de golpe.
- Si el fondo ya está activo no se repite la animación.
- `layerbg::BLACK_BASE` representa la imagen anterior negra en la capa estática y en el motor live.
- Los candados `restore_static.lock` y `restore_live.lock` evitan que dos restauraciones del mismo tipo se solapen.
