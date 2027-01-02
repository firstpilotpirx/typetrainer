import { AppBar } from "./app-bar";
import { Banner } from "./banner";
import { OpenedPlace } from "./opened-place";
import { TestOrResults } from "./test-or-results";
import { PLACES, usePage } from "./use-page";

interface TroubleProps {
  /** The trainer does not answer. */
  readonly silent: boolean;
  /** Why the trainer refused. */
  readonly trouble: string | undefined;
}

/** What is wrong with the trainer, over every screen. */
function Trouble({ silent, trouble }: TroubleProps) {
  return (
    <>
      {silent && (
        <Banner title="The trainer does not answer.">
          Start it in a terminal: <code className="font-code">typetrainer serve</code>
        </Banner>
      )}
      {!silent && trouble !== undefined && <Banner title="The trainer could not do its part.">{trouble}</Banner>}
    </>
  );
}

interface AppProps {
  /** Loads the page again. */
  readonly reload?: () => void;
}

function reloadPage(): void {
  globalThis.location.reload();
}

/** The whole page: the menu and the screen it opens. */
export function App({ reload = reloadPage }: AppProps) {
  const page = usePage(reload);
  const { view, place, onOpen, learning, repeat } = page;
  return (
    <>
      <AppBar places={PLACES} current={place} onOpen={onOpen} />
      <Trouble
        silent={view.silent || learning.silent || repeat.silent}
        trouble={view.trouble ?? learning.trouble ?? repeat.trouble}
      />
      <main className="px-8">
        <OpenedPlace {...page} />
        <TestOrResults {...page} />
      </main>
    </>
  );
}
