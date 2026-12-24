using System.IO.MemoryMappedFiles;

namespace InfoPanel.Plugins
{
    /// <summary>
    /// The only part of the host that cannot run outside Windows: named mappings.
    /// Declared in a parent namespace of the host and of the image writer, this type wins over
    /// System.IO.MemoryMappedFiles.MemoryMappedFile, so their sources compile unchanged and
    /// get a mapping backed by a file instead. The name still travels on the wire as it is.
    /// </summary>
    public sealed class MemoryMappedFile : IDisposable
    {
        private readonly System.IO.MemoryMappedFiles.MemoryMappedFile _inner;

        private MemoryMappedFile(System.IO.MemoryMappedFiles.MemoryMappedFile inner) => _inner = inner;

        public static MemoryMappedFile CreateOrOpen(string name, long capacity)
        {
            Directory.CreateDirectory("maps");
            return new(System.IO.MemoryMappedFiles.MemoryMappedFile.CreateFromFile(
                Path.Combine("maps", name), FileMode.Create, null, capacity));
        }

        public MemoryMappedViewAccessor CreateViewAccessor(long offset, long size) =>
            _inner.CreateViewAccessor(offset, size);

        public void Dispose() => _inner.Dispose();
    }
}
