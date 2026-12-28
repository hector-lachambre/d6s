'use client';

import { useLayoutEffect, useRef } from 'react';
import Link from 'next/link';
import DiagramTransition from './DiagramTransition';
import { mountPlayer } from '../src/film/player';
import { asset } from '../src/paths.ts';
import Copy from './Copy';
import Source from './Source';

export default function Film({ source }: { source: string }) {
  const host = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => mountPlayer(host.current!), []);
  return <div ref={host} style={{ display: 'contents' }} data-highlights="">
    <section className="demo" id="demo" aria-label="Diagram generation">
      <div className="output">
        <div className="stage">
          <DiagramTransition name="film">
            <div className="diagram-viewport">
              <svg id="drawing" viewBox="-20 -90 1240 720" role="img" aria-label="Order processing. The web shop sends orders through the API gateway. The order service writes to PostgreSQL and publishes Kafka events. Billing charges Stripe and shipping books a pickup through the carrier API.">
                <defs>
                  <marker id="arrow" viewBox="0 0 15 14" refX="3" refY="7" markerWidth="15" markerHeight="14" markerUnits="userSpaceOnUse" orient="auto">
                    <path d="M14 7 1 .5Q-.5 0 0 1.5L2 7 0 12.5Q-.5 14 1 13.5Z"/>
                  </marker>
                </defs>
                <text className="diagram-title" x="0" y="-35">Order processing</text>
                <g className="legend">
                  <path d="M994 -43h48" markerEnd="url(#arrow)" strokeDasharray="9 8"/>
                  <text x="1071" y="-35">Asynchronous</text>
                </g>
                <g className="composition">
                  <rect className="boundary" x="208" y="0" width="768" height="600" rx="32"/>
                  <path className="openings" d="M208 124L208 148M976 124L976 148M976 492L976 516"/>
                  <text className="group-title" x="240" y="45">Commerce platform</text>
                  <g className="links">
                    <path d="M128 136L228 136"/>
                    <path d="M352 201L352 244"/>
                    <path d="M352 385L352 428"/>
                    <path d="M465 320L612 320" strokeDasharray="9 8.25"/>
                    <path d="M736 255L736 212" strokeDasharray="9 8"/>
                    <path d="M736 385L736 428" strokeDasharray="9 8"/>
                    <path d="M849 136L1045 136"/>
                    <path d="M849 504L1049 504"/>
                  </g>
                  <g className="actors">
                    <g transform="translate(64 136)">
                      <g transform="translate(-20 -54) scale(1.67)" className="glyph"><circle cx="12" cy="7" r="4.25"/>
                        <path d="M3.75 21c.25-4.4 3.36-6.75 8.25-6.75s8 2.35 8.25 6.75Z"/></g>
                      <text y="16">Web shop</text>
                      <text className="description" y="43">Next.js</text>
                    </g>
                    <g transform="translate(352 136)">
                      <rect x="-112" y="-64" width="224" height="128" rx="20"/>
                      <g transform="translate(-16 -46) scale(1.33)" className="glyph"><path d="M8 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h3M16 3h3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-3M7 12h10m-4-4 4 4-4 4"/></g>
                      <text y="16">API gateway</text>
                      <text className="description" y="43">TLS, rate limits</text>
                    </g>
                    <g className="primary-node" transform="translate(352 320)">
                      <rect x="-112" y="-64" width="224" height="128" rx="20"/>
                      <g transform="translate(-16 -46) scale(1.33)" className="glyph"><path d="M10.5 2.6a3 3 0 0 1 3 0l6 3.46A3 3 0 0 1 21 8.66v6.68a3 3 0 0 1-1.5 2.6l-6 3.46a3 3 0 0 1-3 0l-6-3.46a3 3 0 0 1-1.5-2.6V8.66a3 3 0 0 1 1.5-2.6Z"/>
                        <circle cx="12" cy="12" r="3.5"/></g>
                      <text y="16">Order service</text>
                      <text className="description" y="43">validates and prices</text>
                    </g>
                    <g className="store" transform="translate(352 504)">
                      <path d="M-112-46C-112-70 112-70 112-46V46C112 70-112 70-112 46Z"/>
                      <path d="M-112-46C-112-22 112-22 112-46" fill="none"/>
                      <text y="13">Orders</text>
                      <text className="description" y="40">PostgreSQL</text>
                    </g>
                    <g className="queue" transform="translate(736 320)">
                      <rect x="-112" y="-64" width="224" height="128" rx="32"/>
                      <path d="M-78-64C-108-64-108 64-78 64" fill="none"/>
                      <path d="M78-64C108-64 108 64 78 64" fill="none"/>
                      <g transform="translate(-16 -46) scale(1.33)" className="glyph"><path d="M2 4h20M2 20h20"/>
                        <rect x="3" y="8" width="4" height="8" rx="1.25"/>
                        <rect x="10" y="8" width="4" height="8" rx="1.25"/>
                        <rect x="17" y="8" width="4" height="8" rx="1.25"/></g>
                      <text y="16">Order events</text>
                      <text className="description" y="43">Kafka topic</text>
                    </g>
                    <g transform="translate(736 136)">
                      <rect x="-112" y="-64" width="224" height="128" rx="20"/>
                      <g transform="translate(-16 -46) scale(1.33)" className="glyph"><path d="M10.5 2.6a3 3 0 0 1 3 0l6 3.46A3 3 0 0 1 21 8.66v6.68a3 3 0 0 1-1.5 2.6l-6 3.46a3 3 0 0 1-3 0l-6-3.46a3 3 0 0 1-1.5-2.6V8.66a3 3 0 0 1 1.5-2.6Z"/>
                        <circle cx="12" cy="12" r="3.5"/></g>
                      <text y="16">Billing</text>
                      <text className="description" y="43">invoices and refunds</text>
                    </g>
                    <g transform="translate(736 504)">
                      <rect x="-112" y="-64" width="224" height="128" rx="20"/>
                      <g transform="translate(-16 -46) scale(1.33)" className="glyph"><path d="M10.5 2.6a3 3 0 0 1 3 0l6 3.46A3 3 0 0 1 21 8.66v6.68a3 3 0 0 1-1.5 2.6l-6 3.46a3 3 0 0 1-3 0l-6-3.46a3 3 0 0 1-1.5-2.6V8.66a3 3 0 0 1 1.5-2.6Z"/>
                        <circle cx="12" cy="12" r="3.5"/></g>
                      <text y="16">Shipping</text>
                      <text className="description" y="43">labels and tracking</text>
                    </g>
                    <g transform="translate(1128 136)">
                      <g transform="translate(-20 -54) scale(1.67)" className="glyph"><path d="M10 4H6a3 3 0 0 0-3 3v11a3 3 0 0 0 3 3h11a3 3 0 0 0 3-3v-4M14 3h7v7M21 3 10 14"/></g>
                      <text y="16">Stripe</text>
                      <text className="description" y="43">card payments</text>
                    </g>
                    <g transform="translate(1128 504)">
                      <g transform="translate(-20 -54) scale(1.67)" className="glyph"><path d="M10 4H6a3 3 0 0 0-3 3v11a3 3 0 0 0 3 3h11a3 3 0 0 0 3-3v-4M14 3h7v7M21 3 10 14"/></g>
                      <text y="16">Carrier API</text>
                    </g>
                  </g>
                  <g className="edge-labels">
                    <text x="167.64" y="122">HTTPS</text>
                    <text x="424.96" y="232.5">POST /orders</text>
                    <text x="393.39" y="416.5">writes</text>
                    <text x="544" y="306">order.created</text>
                    <text x="928.62" y="122">charge</text>
                    <text x="912.7" y="490">book pickup</text>
                  </g>
                </g>
              </svg>
            </div>
          </DiagramTransition>
          <div id="filmstrip" role="group" aria-label="Nearby layouts"></div>
          <div className="controls">
            <button id="previous-layout" aria-label="Previous layout" title="Previous layout"><svg viewBox="0 0 24 24"><path d="M5 5v14"/><path d="M18 5 8 12l10 7Z" fill="currentColor"/></svg></button>
            <button id="toggle" aria-label="Play animation"><svg viewBox="0 0 24 24"><use href="#play"/></svg></button>
            <button id="next-layout" aria-label="Next layout" title="Next layout"><svg viewBox="0 0 24 24"><path d="M19 5v14"/><path d="M6 5 16 12 6 19Z" fill="currentColor"/></svg></button>
            <div className="timeline">
              <svg id="score-plot" viewBox="0 0 460 60" preserveAspectRatio="none" aria-hidden="true">
                <defs>
                  <linearGradient id="score-fade" x2="0" y2="1">
                    <stop stopColor="currentColor" stopOpacity=".24"/>
                    <stop offset="1" stopColor="currentColor" stopOpacity="0"/>
                  </linearGradient>
                </defs>
                <path id="score-trail"/>
                <path id="score-area" fill="url(#score-fade)" stroke="none"/>
                <path id="score-line"/>
              </svg>
              <span id="score-point" aria-hidden="true"></span>
              <input id="position" type="range" min="0" max="1000" defaultValue="1000" aria-label="Layout animation" />
            </div>
            <span id="stage-name"></span>
            <div className="score">
              <span>Score</span>
              <strong id="film-score"></strong>
            </div>
            <div className="film-actions">
              <details className="playback-settings">
                <summary aria-label="Playback settings and layout scoring" title="Playback settings and layout scoring">
                  <svg viewBox="0 0 24 24" aria-hidden="true">
                    <path d="M3 7h3m5 0h10M3 17h10m5 0h3"/>
                    <circle cx="8.5" cy="7" r="2.5"/><circle cx="15.5" cy="17" r="2.5"/>
                  </svg>
                </summary>
                <div>
                  <label>
                    Playback mode
                    <select id="film-order" aria-label="Layout playback mode">
                      <option value="alignment">Alignment</option>
                      <option value="particles">Particles</option>
                      <option value="highlights">Highlights</option>
                      <option value="score">All by score</option>
                      <option value="search">Search order</option>
                    </select>
                  </label>
                  <p>Layout <strong id="layout-number"></strong> / <span id="layout-count"></span></p>
                  <p>Bends, crossings and longer links increase the score. The lowest of 275 scores wins.</p>
                  <Link href="/docs/composition/">Composition and routing
                    <svg viewBox="0 0 24 24"><use href="#external"/></svg>
                  </Link>
                </div>
              </details>
              <button id="show-code" aria-haspopup="dialog" aria-label="View diagram source" title="View diagram source">
                <svg viewBox="0 0 24 24"><use href="#code"/></svg>
              </button>
              <button id="zoom-film" aria-pressed="false" aria-label="Zoom diagram" title="Zoom diagram">
                <svg viewBox="0 0 24 24"><circle cx="10" cy="10" r="7"/><path d="M15 15l6 6M7 10h6"/><path d="M10 7v6"/></svg>
              </button>
              <button id="enlarge" aria-haspopup="dialog" aria-label="Expand diagram" title="Expand diagram"><svg viewBox="0 0 24 24"><use href="#expand"/></svg></button>
            </div>
          </div>
        </div>
      </div>
    </section>
    <dialog id="expanded" aria-label="Layout playback"></dialog>
    <dialog id="source-dialog" aria-labelledby="source-name">
      <div className="source">
        <div className="bar">
          <svg viewBox="0 0 24 24"><path d="M14 2H6a2 2 0 0 0-2 2v16q0 2 2 2h12q2 0 2-2V8ZM14 2v6h6M10 12l-2.5 2.5L10 17m4-5 2.5 2.5L14 17"/></svg>
          <strong id="source-name">order-processing.d6s</strong>
          <a id="save-source" href={asset('examples/order-processing.d6s')} download="order-processing.d6s" aria-label="Download order-processing.d6s" title="Download order-processing.d6s"><svg viewBox="0 0 24 24"><use href="#download"/></svg></a>
          <Copy text={source} target="source" label="Copy source" />
          <button className="dismiss" aria-label="Close source"><svg viewBox="0 0 24 24"><use href="#close"/></svg></button>
        </div>
        <pre tabIndex={0}><Source id="source" text={source} /></pre>
      </div>
    </dialog>
  </div>;
}
