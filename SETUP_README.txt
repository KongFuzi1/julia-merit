Julia-Merit - Invoice Tool
==========================

Automates invoice data extraction and submission to Merit Aktiva.
Upload a PDF invoice, review the extracted data, submit to Merit.


SETUP (one-time)
----------------

1. Open the JuliaMerit folder

2. Open the file called ".env" with TextEdit
   (If you don't see it: in Finder press Cmd+Shift+. to show hidden files)

3. Fill in your credentials:
   - MERIT_API_ID     = your Merit API ID
   - MERIT_API_KEY    = your Merit API key
   - ANTHROPIC_API_KEY = will be provided to you

4. Save and close the file


HOW TO USE
----------

1. Double-click "start.command"
   - If macOS says "cannot be opened": right-click > Open > Open
   - If you get a security warning: go to System Preferences >
     Privacy & Security > click "Open Anyway"
   - A terminal window will open — leave it running

2. Open your browser and go to:
   http://localhost:3000

3. Upload a PDF invoice (drag & drop or click to select)

4. The AI will extract invoice data — review it in the form

5. Fix anything that looks wrong (all fields are editable)

6. Click "Submit to Merit Aktiva"

7. When done, close the terminal window to stop the program


TROUBLESHOOTING
---------------

"Port already in use"
  Another copy is already running. Close the other terminal window first.

"Cannot connect to Merit"
  Check your internet connection and that MERIT_API_ID / MERIT_API_KEY
  are correct in the .env file.

"Extraction failed"
  Check that ANTHROPIC_API_KEY is correct in the .env file.

App won't start at all
  Make sure all files are in the same folder:
    - julia-merit (the application)
    - frontend/ (folder with the web interface)
    - prompts/ (folder with AI instructions)
    - .env (your settings)


UPDATES
-------

When you receive a new version, replace the files in this folder
with the new ones. Your .env file (credentials) will not change.
