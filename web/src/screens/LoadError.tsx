/** A game that couldn't be loaded (an unknown ID in the URL, say), with the way back. */
export function LoadError({ message }: { message: string }) {
  return (
    <main>
      <p role="alert">Couldn't load this game: {message}</p>
      <a href="#/">Your cases</a>
    </main>
  );
}
