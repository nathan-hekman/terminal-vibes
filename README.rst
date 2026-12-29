Terminal Vibes
==============

A jellyfish pulses, a shark banks, and a humpback swims with her calf.
Watch eight ocean scenes in a terminal, or keep the ocean moving while
you work in Apple's Terminal.app.

.. image:: media/ocean.gif
   :alt: A preview of all eight scenes, including jellyfish, a shark, clownfish, a whale and calf, manta rays and two drifting colonies.

Install
-------

Build with Rust 1.94 or newer and Make. On a Mac, install the Xcode
Command Line Tools for the Swift companion.

.. code-block:: sh

   git clone https://github.com/nathan-hekman/terminal-vibes.git
   cd terminal-vibes
   make install
   ~/.local/bin/terminal-vibes

If your PATH includes ``~/.local/bin``, you can use the shorter commands below.
To try the screensaver without installing it, run ``cargo run --release --locked``
in a truecolor Unix terminal.

Terminal.app
------------

.. code-block:: sh

   terminal-vibes background
   terminal-vibes background --scene whale --opacity 0.18
   terminal-vibes background --idle 60
   terminal-vibes behind
   terminal-vibes status
   terminal-vibes stop

Each start command replaces the current settings. The wave icon in the Mac
menu bar lets you pause, choose a scene or quit.

* **background** draws a faint, click-through layer over each Terminal window.
  It works with opaque profiles. Opacity defaults to 0.24 and ranges from
  0.02 to 0.50. Increase it for brighter animals.
* **behind** puts the animation underneath each window. Use a translucent
  profile with little or no blur. Apple documents the controls in
  `Terminal profile settings <https://support.apple.com/guide/terminal/trmltxt/mac>`_.
* **--idle 60** waits for a minute without keyboard or mouse activity on the
  Mac. Input hides the animation. The shell stays active.

The companion follows window positions on the current desktop. It can lag
briefly during a drag or a Space change. It uses window geometry and stacking
order, never captures the screen and never reads your shell output.
It leaves Terminal profiles, startup files and login items alone.
After logging back in, run the start command again.

Full-window screensaver
-----------------------

.. code-block:: sh

   terminal-vibes
   terminal-vibes --scene shark --seconds 30
   terminal-vibes --scene clownfish --speed 0.7 --fps 20

Press **Space** to pause or resume. Use **n** and **p** or the arrow keys
to switch scenes. **a** resumes the rotation. Press **q** to return to the
shell. The screensaver occupies that terminal until you exit.

Choose ``jellyfish``, ``shark``, ``bloom``, ``clownfish``, ``rays``, ``whale``,
``curl`` or ``colony``. The default, ``all``, changes scenes every 14 seconds.
Both modes accept ``--speed`` from 0.1 to 4 and ``--fps`` from 1 to 30.
If a fish looks stretched, set ``--ratio`` to your terminal cell width
divided by its height. A larger window or smaller font reveals more detail.

To remove both programs, run ``make uninstall`` from the checkout.

How it moves
------------

The Rust renderer draws a 320 × 144 frame from elapsed time. In the shell,
each character represents four samples using two colors and a Unicode block.
The Mac companion shares one image across the windows. Both run locally,
without audio, network access or a Codex account.

The jellyfish, mantas, colonies and terminal color fitting come from
`OpenAI Codex CLI 0.180.0 <https://github.com/openai/codex/tree/rust-v0.180.0/codex-rs/tui/src/recap>`_.
Terminal Vibes adds the shark, whale and calf, clownfish and anemones,
continuous playback and the Mac companion. See `NOTICE <NOTICE>`_ and
`LICENSE <LICENSE>`_ for attribution and Apache 2.0 terms.

The preview shows short excerpts from the renderer. To regenerate it with
FFmpeg, run ``media/preview.sh``.
