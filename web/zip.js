const encoder = new TextEncoder();
const littleEndian = true;
const dosDate = 0x21; // 1980-01-01

function crc32(bytes) {
  let crc = 0xffffffff;
  for (const byte of bytes) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) {
      crc = (crc >>> 1) ^ (crc & 1 ? 0xedb88320 : 0);
    }
  }
  return (~crc) >>> 0;
}

// A ZIP with uncompressed UTF-8 text files, small enough to use standard ZIP headers.
export function zipTextFiles(files) {
  const entries = Object.entries(files).map(([name, text]) => ({ name: encoder.encode(name), data: encoder.encode(text) }));
  const localSize = entries.reduce((sum, { name, data }) => sum + 30 + name.length + data.length, 0);
  const directorySize = entries.reduce((sum, { name }) => sum + 46 + name.length, 0);
  const bytes = new Uint8Array(localSize + directorySize + 22);
  const view = new DataView(bytes.buffer);
  const u16 = (offset, value) => view.setUint16(offset, value, littleEndian);
  const u32 = (offset, value) => view.setUint32(offset, value, littleEndian);
  let local = 0;
  let directory = localSize;
  for (const { name, data } of entries) {
    const crc = crc32(data);
    // Local file header, followed by filename and file data.
    u32(local, 0x04034b50);
    u16(local + 4, 20);
    u16(local + 6, 0x0800); // UTF-8 names
    u16(local + 12, dosDate);
    u32(local + 14, crc);
    u32(local + 18, data.length);
    u32(local + 22, data.length);
    u16(local + 26, name.length);
    bytes.set(name, local + 30);
    bytes.set(data, local + 30 + name.length);

    // Central directory record pointing to that local header.
    u32(directory, 0x02014b50);
    u16(directory + 4, 20);
    u16(directory + 6, 20);
    u16(directory + 8, 0x0800);
    u16(directory + 14, dosDate);
    u32(directory + 16, crc);
    u32(directory + 20, data.length);
    u32(directory + 24, data.length);
    u16(directory + 28, name.length);
    u32(directory + 42, local);
    bytes.set(name, directory + 46);

    local += 30 + name.length + data.length;
    directory += 46 + name.length;
  }
  u32(directory, 0x06054b50); // End of central directory
  u16(directory + 8, entries.length);
  u16(directory + 10, entries.length);
  u32(directory + 12, directorySize);
  u32(directory + 16, localSize);
  return bytes;
}
