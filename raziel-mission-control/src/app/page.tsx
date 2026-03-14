'use client';

import React, { useState } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import { Preloader } from '@/components/Preloader';
import { StatusBar, Sidebar, LogStream } from '@/components/Dashboard';
import { SwarmVisualizer } from '@/components/SwarmVisualizer';
import { Terminal, Shield, Zap, Cpu, Sparkles } from 'lucide-react';

export default function MissionControl() {
  const [isBooted, setIsBooted] = useState(false);

  return (
    <main className="relative min-h-screen bg-black overflow-hidden selection:bg-accent-blue/30">
      {/* Cinematic Effects */}
      <div className="scanlines grain" />
      
      <AnimatePresence mode="wait">
        {!isBooted ? (
          <Preloader key="boot" onComplete={() => setIsBooted(true)} />
        ) : (
          <motion.div
            key="dashboard"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            transition={{ duration: 1 }}
            className="flex flex-col h-screen"
          >
            {/* Mission Control UI */}
            <StatusBar />
            
            <div className="flex flex-1 overflow-hidden relative">
              <Sidebar />
              
              {/* Main Deck (Swarm Observation) */}
              <div className="flex-1 relative flex flex-col">
                <SwarmVisualizer />
                
                {/* Hero Overlay */}
                <div className="relative z-10 flex-1 flex flex-col items-center justify-center p-8 pointer-events-none">
                  <motion.div
                    initial={{ opacity: 0, y: 20 }}
                    animate={{ opacity: 1, y: 0 }}
                    transition={{ delay: 0.5 }}
                    className="text-center space-y-4 max-w-2xl"
                  >
                    <div className="inline-flex items-center gap-2 px-3 py-1 rounded-full glass border-white/10 text-[10px] uppercase tracking-widest text-accent-cyan font-bold">
                       <Sparkles className="w-3 h-3" />
                       Neuro-Symbolic Swarm Online
                    </div>
                    <h1 className="text-7xl font-bold tracking-tighter text-white">
                       RAZIEL <span className="text-accent-blue">SUPREME</span>
                    </h1>
                    <p className="text-sm text-white/40 font-mono tracking-wide leading-relaxed">
                       Sovereign Multi-Agent Coding Intelligence is currently idling at a <span className="text-accent-yellow">TRANSCENDENT</span> aura. Standing by for celestial directives.
                    </p>
                  </motion.div>
                </div>

                {/* Quick Info Bar */}
                <div className="absolute bottom-4 right-6 z-10 flex gap-4 pointer-events-none">
                   {[
                     { label: "Entropy", val: "0.012", col: "text-accent-purple" },
                     { label: "Void Score", val: "1.618", col: "text-accent-cyan" },
                     { label: "EDP Delta", val: "-42.5%", col: "text-accent-yellow" },
                   ].map((stat, i) => (
                     <div key={i} className="glass px-4 py-2 rounded-lg border-white/5 flex flex-col gap-1">
                        <span className="text-[8px] uppercase tracking-widest text-white/30 font-bold">{stat.label}</span>
                        <span className={`text-xs font-mono font-bold ${stat.col}`}>{stat.val}</span>
                     </div>
                   ))}
                </div>
              </div>
            </div>

            <LogStream />
          </motion.div>
        )}
      </AnimatePresence>
    </main>
  );
}
