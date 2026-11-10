import type { BlockPage } from "../../contract/run/block-contract.ts";
import type { MarkhorApi } from "../../api/markhor-api.ts";
import {
  createTranscriptStore,
  type TranscriptStore,
} from "../../transcript/store/transcript-store.ts";
import type { SnapshotCache } from "../snapshot-cache.ts";
import { touchWarm } from "../warm-chats.ts";

type StoreOptions = {
  api: MarkhorApi;
  onUnauthorized(): void;
  snapshots?: SnapshotCache;
  onNewestPage?(conversationId: string, page: BlockPage): void;
};

export function createChatStores(options: StoreOptions) {
  const { api } = options;
  const stores = new Map<string, TranscriptStore>();
  const held = new Map<string, number>();
  let recent: string[] = [];

  function warm(conversationId: string): [TranscriptStore, Promise<void>] {
    const touched = touchWarm(recent, conversationId, held);
    let store = stores.get(conversationId);
    let loading = Promise.resolve();

    recent = touched.recent;

    for (const evicted of touched.evicted) {
      stores.get(evicted)?.dispose();
      stores.delete(evicted);
    }

    if (!store) {
      store = createTranscriptStore(conversationId, {
        getBlocks: api.getBlocks,
        onUnauthorized: options.onUnauthorized,
        snapshots: options.snapshots,
        onNewestPage: options.onNewestPage,
      });
      stores.set(conversationId, store);
      loading = store.load();
    }

    return [store, loading];
  }

  return {
    stores,
    dispose(): void {
      stores.forEach((store) => store.dispose());
      stores.clear();
      recent = [];
    },
    api: {
      /* opens a chat; loads it unless warm */
      view(conversationId: string): TranscriptStore {
        return warm(conversationId)[0];
      },
      /* mounted chats stay warm until released */
      hold(conversationId: string): () => void {
        held.set(conversationId, (held.get(conversationId) ?? 0) + 1);

        return () => {
          const count = (held.get(conversationId) ?? 1) - 1;

          if (count > 0) {
            held.set(conversationId, count);
          } else {
            held.delete(conversationId);
          }
        };
      },
      preload: (conversationId: string): Promise<void> => warm(conversationId)[1],
      reload(conversationId: string): void {
        void stores.get(conversationId)?.load();
      },
      warmIds: (): readonly string[] => recent,
      peek: (conversationId: string): TranscriptStore | undefined => stores.get(conversationId),
    },
  };
}
