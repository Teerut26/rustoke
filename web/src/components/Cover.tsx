import { Music } from 'lucide-react'
import { useState } from 'react'

/**
 * The song's cover, or a note when it has none or the phone cannot load it.
 * `eager` is for the playing song; those in lists load when scrolled to.
 */
export function Cover({ url, size, eager = false }: { url: string | null; size: number; eager?: boolean }) {
  const [failed, setFailed] = useState<string | null>(null)
  return (
    <span className="cover" style={{ width: size, height: size }} aria-hidden>
      {url && url !== failed ? (
        // Without a referrer, so that the link to this party stays private.
        <img
          key={url}
          src={url}
          alt=""
          loading={eager ? 'eager' : 'lazy'}
          referrerPolicy="no-referrer"
          onError={() => setFailed(url)}
          // For a video that is gone, YouTube answers with a small grey picture.
          onLoad={(e) => e.currentTarget.naturalWidth <= 120 && setFailed(url)}
        />
      ) : (
        <Music size={size * 0.45} />
      )}
    </span>
  )
}
