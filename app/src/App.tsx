import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

/** A placeholder that shows React can reach Rust. The real screens replace it. */
export function App() {
  const [minutes, setMinutes] = useState<number>();
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    invoke<number>("max_daily_minutes").then(setMinutes, () => setFailed(true));
  }, []);

  return (
    <main className="flex min-h-screen flex-col items-center justify-center gap-2">
      <h1 className="text-xl font-semibold">Anti Gaming</h1>
      {failed && <p role="alert">The app could not read the daily limit.</p>}
      {minutes !== undefined && (
        <p>At most {minutes} minutes of games a day.</p>
      )}
    </main>
  );
}
