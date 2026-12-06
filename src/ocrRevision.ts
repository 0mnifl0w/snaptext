/** Never pair an OCR result with pixels edited after the request began. */
export async function recognizeAtRevision(
  currentRevision: () => number,
  recognize: () => Promise<string>,
  accept: (text: string) => void,
): Promise<boolean> {
  const revision = currentRevision();
  const text = await recognize();
  if (revision !== currentRevision()) return false;
  accept(text);
  return true;
}
