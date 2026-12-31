"use client"

import { useEffect, useRef, useState } from "react"
import { Globe2, MapPin, Layers } from "lucide-react"
import type * as LeafletTypes from "leaflet"

export interface GeoNode {
  code: string
  label: string
  lon: number
  lat: number
  value: number
  kind: "demand" | "warehouse"
}

const COUNTRY_COORDS: Record<string, { label: string; lon: number; lat: number }> = {
  US: { label: "United States (us-east-2)", lon: -82.99, lat: 39.96 },
  CA: { label: "Canada (Toronto)", lon: -79.38, lat: 43.65 },
  BR: { label: "Brazil (São Paulo)", lon: -46.63, lat: -23.55 },
  UK: { label: "United Kingdom (London)", lon: -0.12, lat: 51.51 },
  GB: { label: "United Kingdom (London)", lon: -0.12, lat: 51.51 },
  DE: { label: "Germany (Frankfurt)", lon: 8.68, lat: 50.11 },
  FR: { label: "France (Paris)", lon: 2.35, lat: 48.86 },
  NL: { label: "Netherlands (Amsterdam)", lon: 4.9, lat: 52.37 },
  NG: { label: "Nigeria (Lagos Hub)", lon: 3.38, lat: 6.52 },
  ZA: { label: "South Africa (Johannesburg)", lon: 28.05, lat: -26.2 },
  AE: { label: "UAE (Dubai)", lon: 55.27, lat: 25.2 },
  IN: { label: "India (Mumbai)", lon: 72.88, lat: 19.08 },
  SG: { label: "Singapore", lon: 103.82, lat: 1.35 },
  JP: { label: "Japan (Tokyo)", lon: 139.69, lat: 35.69 },
  AU: { label: "Australia (Sydney)", lon: 151.21, lat: -33.87 },
}

const REGION_COORDS: Record<string, { lon: number; lat: number }> = {
  "us-east-1": { lon: -77.49, lat: 39.04 },
  "us-east-2": { lon: -82.99, lat: 39.96 },
  "us-west-1": { lon: -121.89, lat: 37.33 },
  "us-west-2": { lon: -120.2, lat: 45.84 },
  "eu-west-1": { lon: -6.26, lat: 53.35 },
  "eu-west-2": { lon: -0.12, lat: 51.51 },
  "eu-central-1": { lon: 8.68, lat: 50.11 },
  "af-south-1": { lon: 18.42, lat: -33.92 },
  "me-central-1": { lon: 55.27, lat: 25.2 },
  "ap-south-1": { lon: 72.88, lat: 19.08 },
  "ap-southeast-1": { lon: 103.82, lat: 1.35 },
  "ap-northeast-1": { lon: 139.69, lat: 35.69 },
  "ap-southeast-2": { lon: 151.21, lat: -33.87 },
  "sa-east-1": { lon: -46.63, lat: -23.55 },
}

const TILE_LAYERS = {
  dark: {
    name: "Dark OpenStreetMap",
    url: "https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png",
    attribution: '&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors',
    className: "osm-dark-tiles",
  },
  osm: {
    name: "Standard OpenStreetMap",
    url: "https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png",
    attribution: '&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors',
    className: "",
  },
} as const

export function SupplyNetworkMap({
  countryRows,
  warehouses = [],
  onSelectRegion,
}: {
  countryRows: { name: string; value: number }[]
  warehouses?: { name: string; latitude?: number | null; longitude?: number | null; region?: string }[]
  onSelectRegion?: (code: string) => void
}) {
  const containerRef = useRef<HTMLDivElement | null>(null)
  const mapRef = useRef<LeafletTypes.Map | null>(null)
  const tileRef = useRef<LeafletTypes.TileLayer | null>(null)
  const overlayRef = useRef<LeafletTypes.LayerGroup | null>(null)
  const [tileStyle, setTileStyle] = useState<"dark" | "osm">("dark")
  const [selected, setSelected] = useState<GeoNode | null>(null)
  const [leafletReady, setLeafletReady] = useState(false)

  const liveNodes: GeoNode[] = []
  countryRows.forEach((row) => {
    const key = row.name.toUpperCase()
    const coord = COUNTRY_COORDS[key]
    if (coord) {
      liveNodes.push({ code: key, label: coord.label, lon: coord.lon, lat: coord.lat, value: row.value, kind: "demand" })
    }
  })
  warehouses.forEach((wh) => {
    const regionKey = wh.region?.toLowerCase() || ""
    const fallback = REGION_COORDS[regionKey]
    const lat = typeof wh.latitude === "number" ? wh.latitude : fallback?.lat
    const lon = typeof wh.longitude === "number" ? wh.longitude : fallback?.lon
    if (typeof lat === "number" && typeof lon === "number") {
      liveNodes.push({
        code: wh.name,
        label: `${wh.name}${wh.region ? ` · ${wh.region}` : ""}`,
        lon,
        lat,
        value: 1,
        kind: "warehouse",
      })
    }
  })

  // Dynamically load Leaflet CSS + initialize map client-side only (SSR-safe)
  useEffect(() => {
    if (!containerRef.current || mapRef.current) return
    let cancelled = false

    // Inject Leaflet stylesheet once from unpkg CDN (or bundled CSS if present)
    if (!document.getElementById("leaflet-css")) {
      const link = document.createElement("link")
      link.id = "leaflet-css"
      link.rel = "stylesheet"
      link.href = "https://unpkg.com/leaflet@1.9.4/dist/leaflet.css"
      link.crossOrigin = ""
      document.head.appendChild(link)
    }

    import("leaflet").then((L) => {
      if (cancelled || !containerRef.current) return
      const map = L.map(containerRef.current, {
        center: [22, 12],
        zoom: 2,
        minZoom: 1,
        maxZoom: 18,
        worldCopyJump: true,
        zoomControl: true,
      })

      const tiles = L.tileLayer(TILE_LAYERS.dark.url, {
        attribution: TILE_LAYERS.dark.attribution,
        className: TILE_LAYERS.dark.className,
        maxZoom: 19,
      }).addTo(map)

      const overlay = L.layerGroup().addTo(map)

      mapRef.current = map
      tileRef.current = tiles
      overlayRef.current = overlay
      setLeafletReady(true)
    })

    return () => {
      cancelled = true
      if (mapRef.current) {
        mapRef.current.remove()
        mapRef.current = null
        tileRef.current = null
        overlayRef.current = null
      }
    }
  }, [])

  // Switch tile layer (Dark CARTO <-> Standard OpenStreetMap)
  useEffect(() => {
    if (!leafletReady || !mapRef.current) return
    import("leaflet").then((L) => {
      if (!mapRef.current) return
      if (tileRef.current) mapRef.current.removeLayer(tileRef.current)
      tileRef.current = L.tileLayer(TILE_LAYERS[tileStyle].url, {
        attribution: TILE_LAYERS[tileStyle].attribution,
        className: TILE_LAYERS[tileStyle].className,
        maxZoom: 19,
      }).addTo(mapRef.current)
    })
  }, [tileStyle, leafletReady])

  // Render live markers & trade corridor polylines
  useEffect(() => {
    if (!leafletReady || !overlayRef.current) return
    import("leaflet").then((L) => {
      const group = overlayRef.current
      if (!group) return
      group.clearLayers()

      if (liveNodes.length === 0) return

      const maxVal = Math.max(1, ...liveNodes.filter((n) => n.kind === "demand").map((n) => n.value))
      const hub = liveNodes[0]

      liveNodes.slice(1).forEach((node) => {
        L.polyline(
          [
            [hub.lat, hub.lon],
            [node.lat, node.lon],
          ],
          {
            color: node.kind === "warehouse" ? "#10b981" : "#6366f1",
            weight: 1.75,
            opacity: 0.65,
            dashArray: "5 5",
          }
        ).addTo(group)
      })

      liveNodes.forEach((node) => {
        const radius = node.kind === "warehouse" ? 7 : 7 + (node.value / maxVal) * 11
        const color = node.kind === "warehouse" ? "#10b981" : "#6366f1"
        const marker = L.circleMarker([node.lat, node.lon], {
          radius,
          color,
          fillColor: color,
          fillOpacity: 0.55,
          weight: 2,
        })
        marker.bindPopup(
          `<div style="font-size:12px;line-height:1.4">
            <strong>${node.label}</strong><br/>
            <span>Type: ${node.kind}</span><br/>
            <span>Coords: ${node.lat.toFixed(2)}, ${node.lon.toFixed(2)}</span>
            ${node.kind === "demand" ? `<br/><span>Value: <b>${node.value}</b></span>` : ""}
          </div>`
        )
        marker.on("click", () => {
          setSelected(node)
          onSelectRegion?.(node.code)
        })
        marker.addTo(group)
      })

      if (mapRef.current && liveNodes.length > 0) {
        const bounds = L.latLngBounds(liveNodes.map((n) => [n.lat, n.lon] as [number, number]))
        mapRef.current.fitBounds(bounds, { padding: [36, 36], maxZoom: 6 })
      }
    })
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [leafletReady, countryRows, warehouses])

  return (
    <div className="relative w-full rounded-lg border bg-slate-950 overflow-hidden">
      <div className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 border-b border-slate-800 bg-slate-950 text-slate-200">
        <div className="flex items-center gap-2 text-xs">
          <Globe2 className="h-4 w-4 text-indigo-400" />
          <span>OpenStreetMap · Global Demand &amp; Warehouse Network ({liveNodes.length} live nodes)</span>
        </div>
        <div className="flex items-center gap-3 text-[11px] text-slate-400">
          <span className="flex items-center gap-1"><span className="h-2 w-2 rounded-full bg-indigo-400" /> Demand region</span>
          <span className="flex items-center gap-1"><span className="h-2 w-2 rounded-full bg-emerald-400" /> Warehouse pin</span>
          <button
            type="button"
            onClick={() => setTileStyle((t) => (t === "dark" ? "osm" : "dark"))}
            className="inline-flex items-center gap-1 rounded border border-slate-700 bg-slate-900 px-2 py-0.5 text-slate-200 hover:bg-slate-800 transition-colors"
          >
            <Layers className="h-3 w-3" />
            {tileStyle === "dark" ? "Switch to OSM Light" : "Switch to Dark Map"}
          </button>
        </div>
      </div>

      <style jsx global>{`
        .osm-dark-tiles {
          filter: invert(100%) hue-rotate(180deg) brightness(90%) contrast(92%);
        }
      `}</style>
      <div ref={containerRef} className="w-full h-[290px] z-0" aria-label="Interactive OpenStreetMap supply network" />

      {selected && (
        <div className="absolute bottom-3 left-3 z-[400] flex items-center gap-2 rounded-md border border-slate-700 bg-slate-900/95 px-3 py-1.5 text-xs text-slate-100 shadow-lg">
          <MapPin className="h-3.5 w-3.5 text-indigo-400" />
          <span className="font-semibold">{selected.label}</span>
          <span className="text-slate-400 font-mono">
            ({selected.lat.toFixed(2)}, {selected.lon.toFixed(2)})
          </span>
        </div>
      )}

      {liveNodes.length === 0 && (
        <div className="absolute bottom-3 right-3 z-[400] rounded-md bg-slate-900/90 border border-slate-700 px-3 py-1.5 text-[11px] text-slate-200 shadow-md">
          Live map active — connect a Bearer token in <b>Auth</b> to plot tenant demand &amp; PostGIS warehouse pins.
        </div>
      )}
    </div>
  )
}
