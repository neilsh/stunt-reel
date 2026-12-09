"""Import and export Stunt Island `.SET` props through the `stuntreel` CLI."""

bl_info = {
    "name": "Stunt Island set (.SET)",
    "author": "stunt-reel contributors",
    "version": (0, 1, 0),
    "blender": (4, 2, 0),
    "location": "File > Import-Export",
    "description": "Import and export Stunt Island .SET props with the stuntreel CLI",
    "category": "Import-Export",
}


def register() -> None:
    """Register the add-on's preferences, operators and menu entries."""
    from . import addon  # noqa: PLC0415

    addon.register()


def unregister() -> None:
    """Remove what :func:`register` added."""
    from . import addon  # noqa: PLC0415

    addon.unregister()
