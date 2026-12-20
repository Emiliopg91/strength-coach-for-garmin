import { I18nSettingsContext } from "@/context/I18nSettingsContext";
import { ActivityLapDto } from "@/utils/backend/models";
import { useContext, useEffect, useRef, useState } from "react";
import { IconButton, Tooltip } from "@mui/material";
import MapIcon from "@mui/icons-material/Map";
import SatelliteAltIcon from "@mui/icons-material/SatelliteAlt";
import L from "leaflet";
import "leaflet/dist/leaflet.css";

const urls = [
    "https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png",
    "https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}",
];

const BOUNDS_PADDING: L.PointExpression = [20, 20];

/// Map pin of a kind, which sets its color in the CSS, with `content` (SVG) drawn over it
const makePinIcon = (
    kind: "start" | "end" | "lap",
    content: string,
): L.DivIcon =>
    L.divIcon({
        className: "",
        html: `<svg class="activity-map-pin ${kind}" width="25" height="41" viewBox="0 0 25 41" xmlns="http://www.w3.org/2000/svg">
        <path class="pin-body" d="M12.5 0C5.6 0 0 5.6 0 12.5c0 9.4 12.5 28.5 12.5 28.5S25 21.9 25 12.5C25 5.6 19.4 0 12.5 0z"/>
        <circle class="pin-hole" cx="12.5" cy="12.5" r="8"/>
        ${content}
      </svg>`,
        iconSize: [25, 41],
        iconAnchor: [12, 41],
        popupAnchor: [1, -34],
    });

const START_ICON = makePinIcon(
    "start",
    `<path class="pin-mark" d="M10.5 8.5L17.17 12.5L10.5 16.5Z"/>`,
);
const END_ICON = makePinIcon(
    "end",
    `<rect class="pin-mark" x="8.5" y="8.5" width="8" height="8"/>`,
);

const makeLapIcon = (lap: number): L.DivIcon =>
    makePinIcon(
        "lap",
        `<text class="pin-mark" x="12.5" y="12.5">${lap}</text>`,
    );

type Props = {
    validPoints: [number, number][];
    gpsSegments: {
        coordinates: [[number, number], [number, number]];
        color: string;
    }[];
    startPoint: [number, number];
    finishPoint: [number, number];
    laps: ActivityLapDto[];
};

export function ActivityMap({
    validPoints,
    gpsSegments,
    startPoint,
    finishPoint,
    laps,
}: Props) {
    const { translate } = useContext(I18nSettingsContext);
    const [url, setUrl] = useState(1);
    const containerRef = useRef<HTMLDivElement>(null);
    const mapRef = useRef<L.Map | null>(null);
    const tilesRef = useRef<L.TileLayer | null>(null);
    // The view is fitted to the route once; later data changes (activity edits) keep the user's pan/zoom
    const fittedRef = useRef(false);

    useEffect(() => {
        const map = L.map(containerRef.current!, {
            attributionControl: false,
            // The route has a line per pair of points: up to thousands of SVG elements otherwise
            preferCanvas: true,
        });
        mapRef.current = map;
        return () => {
            map.remove();
            mapRef.current = null;
            tilesRef.current = null;
            fittedRef.current = false;
        };
    }, []);

    useEffect(() => {
        const map = mapRef.current!;
        tilesRef.current?.remove();
        tilesRef.current = L.tileLayer(urls[url]).addTo(map);
    }, [url]);

    useEffect(() => {
        const map = mapRef.current!;
        const group = L.layerGroup();

        for (const segment of gpsSegments) {
            L.polyline(segment.coordinates, {
                color: segment.color,
                weight: 4,
                interactive: false,
            }).addTo(group);
        }
        L.marker(startPoint, { icon: START_ICON }).addTo(group);
        L.marker(finishPoint, { icon: END_ICON }).addTo(group);
        for (const lap of laps) {
            if (lap.startLatitude && lap.startLongitude) {
                L.marker([lap.startLatitude, lap.startLongitude], {
                    icon: makeLapIcon(lap.idx + 1),
                }).addTo(group);
            }
        }
        group.addTo(map);

        if (!fittedRef.current) {
            map.fitBounds(validPoints, { padding: BOUNDS_PADDING });
            fittedRef.current = true;
        }

        return () => {
            group.remove();
        };
    }, [validPoints, gpsSegments, startPoint, finishPoint, laps]);

    const toggleMapType = () => {
        setUrl((current) => (current === 0 ? 1 : 0));
    };

    return (
        <div className="activity-map">
            <div ref={containerRef} className="activity-map-canvas" />
            <div className="leaflet-bottom leaflet-right">
                <div className="leaflet-control activity-map-control">
                    <Tooltip
                        title={translate(
                            url === 0 ? "satellite_map" : "street_map",
                        )}
                    >
                        <IconButton size="small" onClick={toggleMapType}>
                            {url === 0 ? (
                                <SatelliteAltIcon fontSize="small" />
                            ) : (
                                <MapIcon fontSize="small" />
                            )}
                        </IconButton>
                    </Tooltip>
                </div>
            </div>
        </div>
    );
}
