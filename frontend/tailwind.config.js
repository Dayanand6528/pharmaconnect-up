/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors: {
        navy: {
          50: '#F0F4F8',
          100: '#D9E2EC',
          200: '#BCCCDC',
          600: '#1D4E89',
          700: '#133B6A',
          800: '#0D2C52',
          900: '#0B2545',
          950: '#071A31',
        },
        trust: {
          50: '#ECFDF3',
          100: '#D1FADF',
          600: '#166534',
          700: '#14532D',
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
