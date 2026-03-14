'use client';

import React, { useState, useEffect, useRef } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import gsap from 'gsap';
import { cn } from '@/lib/utils';

const logs = [
  "BOOTING SOVEREIGN KERNEL v99.0...",
  "INITIALIZING 28D TENSOR HYPER-GRAPH...",
  "DECRYPTING KAIVALYA PROTOCOLS...",
  "SYNCHRONIZING ZERO-POINT ORACLE CONSENSUS...",
  "STABILIZING ENTROPY INVERSION FIELD...",
  "MOUNTING HOLOGRAPHIC VFS...",
  "READY. SOVEREIGN SYNC ESTABLISHED."
];

export function Preloader({ onComplete }: { onComplete: () => void }) {
  const [currentLog, setCurrentLog] = useState(0);
  const [progress, setProgress] = useState(0);
  const [isFinishing, setIsFinishing] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    // Progress Animation
    const interval = setInterval(() => {
      setProgress(prev => {
        if (prev >= 100) {
          clearInterval(interval);
          return 100;
        }
        return prev + 1;
      });
    }, 30);

    // Log Animation
    const logInterval = setInterval(() => {
      setCurrentLog(prev => {
        if (prev >= logs.length - 1) {
          clearInterval(logInterval);
          return prev;
        }
        return prev + 1;
      });
    }, 450);

    // Final Sync
    if (progress === 100) {
      setTimeout(() => {
        setIsFinishing(true);
        setTimeout(onComplete, 1200);
      }, 500);
    }

    return () => {
      clearInterval(interval);
      clearInterval(logInterval);
    };
  }, [progress, onComplete]);

  return (
    <AnimatePresence>
      {!isFinishing && (
        <motion.div
          ref={containerRef}
          initial={{ opacity: 1 }}
          exit={{ opacity: 0, scale: 1.1 }}
          transition={{ duration: 0.8, ease: "easeInOut" }}
          className="fixed inset-0 z-[10000] bg-black flex flex-col items-center justify-center font-mono p-4"
        >
          {/* Scanline & Grain */}
          <div className="scanlines grain" />

          {/* RAZIEL Logo Text */}
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            className="text-accent-blue text-4xl font-bold mb-12 tracking-tighter"
          >
            RAZIEL <span className="text-white opacity-20">v99.0</span>
          </motion.div>

          <div className="w-full max-w-lg space-y-8">
            {/* Terminal Logs */}
            <div className="h-24 overflow-hidden text-xs space-y-2">
              {logs.slice(0, currentLog + 1).map((log, i) => (
                <motion.div
                  key={i}
                  initial={{ opacity: 0, x: -10 }}
                  animate={{ opacity: 1, x: 0 }}
                  className={cn(
                    "flex items-center gap-3",
                    i === currentLog ? "text-accent-cyan" : "text-white/40"
                  )}
                >
                  <span className="opacity-20">[{new Date().toLocaleTimeString()}]</span>
                  <span className="text-accent-blue">0x{Math.random().toString(16).slice(2, 6).toUpperCase()}</span>
                  <span>{log}</span>
                </motion.div>
              ))}
            </div>

            {/* Sovereign Sync Bar */}
            <div className="space-y-2">
              <div className="flex justify-between text-[10px] uppercase tracking-widest text-white/40">
                <span>Sovereign Sync</span>
                <span>{progress}%</span>
              </div>
              <div className="h-[2px] w-full bg-white/5 relative overflow-hidden">
                <motion.div
                  className="absolute inset-y-0 left-0 bg-accent-blue shadow-[0_0_10px_rgba(0,127,255,0.8)]"
                  style={{ width: `${progress}%` }}
                />
              </div>
            </div>

            <div className="flex justify-center">
               <motion.div 
                 animate={{ opacity: [0.2, 0.6, 0.2] }}
                 transition={{ repeat: Infinity, duration: 2 }}
                 className="text-[10px] text-accent-yellow tracking-widest uppercase"
               >
                 Establishing Neuro-Symbolic Consensus
               </motion.div>
            </div>
          </div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
