/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors: {
        navy: {
          50: '#F0F7F8',
          100: '#D9ECEF',
          200: '#B5D9DF',
          600: '#176B7A',
          700: '#115460',
          800: '#0D414B',
          900: '#0B333C',
          950: '#072229',
        },
        trust: {
          50: '#ECFDF5',
          100: '#D1FAE5',
          600: '#047857',
          700: '#065F46',
          800: '#064E3B',
        },
      },
      fontFamily: {
        sans: [
          'Inter',
          'Noto Sans Devanagari',
          'system-ui',
          '-apple-system',
          'Segoe UI',
          'Roboto',
          'sans-serif',
        ],
      },
    },
  },
  plugins: [],
};
