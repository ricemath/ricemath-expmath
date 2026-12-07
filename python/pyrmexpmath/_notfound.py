"""The error raised when the ctypes layer cannot load the C library."""


class LibraryNotFoundError(OSError):
    """The override, packaged or repository release library could not be loaded."""


LibraryNotFoundError.__module__ = "pyrmexpmath._native"
