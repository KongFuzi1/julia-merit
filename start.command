#!/bin/bash
cd "$(dirname "$0")"

# Check .env exists
if [ ! -f .env ]; then
  echo "ERROR: .env file not found!"
  echo ""
  echo "Copy .env.example to .env and fill in your API keys:"
  echo "  cp .env.example .env"
  echo "  open .env"
  echo ""
  read -p "Press Enter to exit..."
  exit 1
fi

echo "Starting Merit Invoice Importer..."
echo "Opening http://localhost:3000 in your browser..."
echo ""
echo "To stop: close this window or press Ctrl+C"
echo "-------------------------------------------"

# Open browser after a short delay
(sleep 2 && open http://localhost:3000) &

./julia-merit

echo ""
echo "Server stopped."
read -p "Press Enter to close..."
