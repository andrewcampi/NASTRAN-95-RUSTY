      PROGRAM MPY3DR
C     Auto-generated bit-exact parity driver for MPY3P (Rusty Etch).
      INTEGER CMN_MPY3CP(2048)
      COMMON /MPY3CP/ CMN_MPY3CP
      INTEGER CMN_MPY3TL(2048)
      COMMON /MPY3TL/ CMN_MPY3TL
      REAL A_Z(2048)
      INTEGER A_IZ(2048)
      DOUBLE PRECISION A_DZ(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_MPY3CP(IDX_K) = 1
  101 CONTINUE
      CMN_MPY3CP(1) = 2
      CMN_MPY3CP(2) = 3
      CMN_MPY3CP(3) = 4
      CMN_MPY3CP(4) = 1
      CMN_MPY3CP(5) = 2
      CMN_MPY3CP(6) = 3
      CMN_MPY3CP(7) = 4
      CMN_MPY3CP(8) = 1
      CMN_MPY3CP(9) = 2
      CMN_MPY3CP(10) = 3
      CMN_MPY3CP(11) = 4
      CMN_MPY3CP(12) = 1
      CMN_MPY3CP(13) = 2
      CMN_MPY3CP(14) = 3
      CMN_MPY3CP(15) = 4
      CMN_MPY3CP(16) = 1
      DO 102 IDX_K = 1, 2048
         CMN_MPY3TL(IDX_K) = 1
  102 CONTINUE
      CMN_MPY3TL(1) = 2
      CMN_MPY3TL(2) = 3
      CMN_MPY3TL(3) = 4
      CMN_MPY3TL(4) = 1
      CMN_MPY3TL(5) = 2
      CMN_MPY3TL(6) = 3
      CMN_MPY3TL(7) = 4
      CMN_MPY3TL(8) = 1
      CMN_MPY3TL(9) = 2
      CMN_MPY3TL(10) = 3
      CMN_MPY3TL(11) = 4
      CMN_MPY3TL(12) = 1
      CMN_MPY3TL(13) = 2
      CMN_MPY3TL(14) = 3
      CMN_MPY3TL(15) = 4
      CMN_MPY3TL(16) = 1
      DO 103 IDX_K = 1, 2048
         A_Z(IDX_K) = 1.0E0
  103 CONTINUE
      A_Z(1) = -0.500000E0
      A_Z(2) = 2.500000E0
      A_Z(3) = -3.250000E0
      A_Z(4) = 2.750000E0
      A_Z(5) = -0.750000E0
      A_Z(6) = -2.000000E0
      A_Z(7) = 3.500000E0
      A_Z(8) = -3.750000E0
      A_Z(9) = 2.000000E0
      A_Z(10) = 2.250000E0
      A_Z(11) = -1.500000E0
      A_Z(12) = 2.500000E0
      A_Z(13) = -2.750000E0
      A_Z(14) = 1.750000E0
      A_Z(15) = -1.750000E0
      A_Z(16) = 3.000000E0
      A_Z(17) = -3.250000E0
      A_Z(18) = 2.500000E0
      A_Z(19) = 2.500000E0
      A_Z(20) = -0.250000E0
      A_Z(21) = -0.250000E0
      A_Z(22) = -2.500000E0
      A_Z(23) = 0.500000E0
      A_Z(24) = -2.000000E0
      A_Z(25) = 0.750000E0
      A_Z(26) = -1.750000E0
      A_Z(27) = 0.250000E0
      A_Z(28) = -0.750000E0
      A_Z(29) = 0.750000E0
      A_Z(30) = 3.750000E0
      A_Z(31) = 0.250000E0
      A_Z(32) = 3.000000E0
      DO 104 IDX_K = 1, 2048
         A_IZ(IDX_K) = 1
  104 CONTINUE
      A_IZ(1) = 1
      A_IZ(2) = 2
      A_IZ(3) = 3
      A_IZ(4) = 4
      A_IZ(5) = 1
      A_IZ(6) = 2
      A_IZ(7) = 3
      A_IZ(8) = 4
      A_IZ(9) = 1
      A_IZ(10) = 2
      A_IZ(11) = 3
      A_IZ(12) = 4
      A_IZ(13) = 1
      A_IZ(14) = 2
      A_IZ(15) = 3
      A_IZ(16) = 4
      A_IZ(17) = 1
      A_IZ(18) = 2
      A_IZ(19) = 3
      A_IZ(20) = 4
      A_IZ(21) = 1
      A_IZ(22) = 2
      A_IZ(23) = 3
      A_IZ(24) = 4
      A_IZ(25) = 1
      A_IZ(26) = 2
      A_IZ(27) = 3
      A_IZ(28) = 4
      A_IZ(29) = 1
      A_IZ(30) = 2
      A_IZ(31) = 3
      A_IZ(32) = 4
      DO 105 IDX_K = 1, 2048
         A_DZ(IDX_K) = 1.0D0
  105 CONTINUE
      A_DZ(1) = 0.750000D0
      A_DZ(2) = -2.750000D0
      A_DZ(3) = 3.500000D0
      A_DZ(4) = 0.750000D0
      A_DZ(5) = 1.750000D0
      A_DZ(6) = -0.250000D0
      A_DZ(7) = -1.750000D0
      A_DZ(8) = 0.250000D0
      A_DZ(9) = 2.250000D0
      A_DZ(10) = -1.250000D0
      A_DZ(11) = -0.500000D0
      A_DZ(12) = -3.750000D0
      A_DZ(13) = -3.000000D0
      A_DZ(14) = 0.750000D0
      A_DZ(15) = -0.750000D0
      A_DZ(16) = -2.500000D0
      A_DZ(17) = 0.250000D0
      A_DZ(18) = 3.500000D0
      A_DZ(19) = 1.000000D0
      A_DZ(20) = 3.250000D0
      A_DZ(21) = 3.750000D0
      A_DZ(22) = 2.000000D0
      A_DZ(23) = 1.500000D0
      A_DZ(24) = -0.750000D0
      A_DZ(25) = 3.750000D0
      A_DZ(26) = 3.000000D0
      A_DZ(27) = 0.750000D0
      A_DZ(28) = 2.250000D0
      A_DZ(29) = -1.500000D0
      A_DZ(30) = -0.500000D0
      A_DZ(31) = -3.000000D0
      A_DZ(32) = 3.750000D0
      CALL MPY3P(A_Z, A_IZ, A_DZ)
      WRITE (6, 900) 1
      DO 106 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  106 CONTINUE
      DO 107 IDX_K = 1, 2048
         IF (A_DZ(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'DZ', IDX_K, A_DZ(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (CMN_MPY3CP(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MPY3CP', IDX_K, CMN_MPY3CP(IDX_K)
         END IF
  108 CONTINUE
      DO 109 IDX_K = 1, 2048
         IF (CMN_MPY3TL(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MPY3TL', IDX_K, CMN_MPY3TL(IDX_K)
         END IF
  109 CONTINUE
C     ---- CASE 2 ----
      DO 110 IDX_K = 1, 2048
         CMN_MPY3CP(IDX_K) = 1
  110 CONTINUE
      CMN_MPY3CP(1) = 1
      CMN_MPY3CP(2) = 2
      CMN_MPY3CP(3) = 3
      CMN_MPY3CP(4) = 4
      CMN_MPY3CP(5) = 1
      CMN_MPY3CP(6) = 2
      CMN_MPY3CP(7) = 3
      CMN_MPY3CP(8) = 4
      CMN_MPY3CP(9) = 1
      CMN_MPY3CP(10) = 2
      CMN_MPY3CP(11) = 3
      CMN_MPY3CP(12) = 4
      CMN_MPY3CP(13) = 1
      CMN_MPY3CP(14) = 2
      CMN_MPY3CP(15) = 3
      CMN_MPY3CP(16) = 4
      DO 111 IDX_K = 1, 2048
         CMN_MPY3TL(IDX_K) = 1
  111 CONTINUE
      CMN_MPY3TL(1) = 1
      CMN_MPY3TL(2) = 2
      CMN_MPY3TL(3) = 3
      CMN_MPY3TL(4) = 4
      CMN_MPY3TL(5) = 1
      CMN_MPY3TL(6) = 2
      CMN_MPY3TL(7) = 3
      CMN_MPY3TL(8) = 4
      CMN_MPY3TL(9) = 1
      CMN_MPY3TL(10) = 2
      CMN_MPY3TL(11) = 3
      CMN_MPY3TL(12) = 4
      CMN_MPY3TL(13) = 1
      CMN_MPY3TL(14) = 2
      CMN_MPY3TL(15) = 3
      CMN_MPY3TL(16) = 4
      DO 112 IDX_K = 1, 2048
         A_Z(IDX_K) = 1.0E0
  112 CONTINUE
      A_Z(1) = -1.000000E0
      A_Z(2) = -1.500000E0
      A_Z(3) = 1.750000E0
      A_Z(4) = 1.250000E0
      A_Z(5) = 0.750000E0
      A_Z(6) = -0.250000E0
      A_Z(7) = 3.750000E0
      A_Z(8) = 2.000000E0
      A_Z(9) = 3.500000E0
      A_Z(10) = 3.750000E0
      A_Z(11) = 0.250000E0
      A_Z(12) = -2.750000E0
      A_Z(13) = 1.750000E0
      A_Z(14) = -1.500000E0
      A_Z(15) = 0.750000E0
      A_Z(16) = -1.500000E0
      A_Z(17) = 3.500000E0
      A_Z(18) = -0.250000E0
      A_Z(19) = 2.250000E0
      A_Z(20) = -3.250000E0
      A_Z(21) = 1.000000E0
      A_Z(22) = -2.250000E0
      A_Z(23) = -2.250000E0
      A_Z(24) = 2.750000E0
      A_Z(25) = 1.750000E0
      A_Z(26) = 1.000000E0
      A_Z(27) = 1.500000E0
      A_Z(28) = -1.000000E0
      A_Z(29) = -1.250000E0
      A_Z(30) = 1.250000E0
      A_Z(31) = -1.750000E0
      A_Z(32) = -1.500000E0
      DO 113 IDX_K = 1, 2048
         A_IZ(IDX_K) = 1
  113 CONTINUE
      A_IZ(1) = 4
      A_IZ(2) = 1
      A_IZ(3) = 2
      A_IZ(4) = 3
      A_IZ(5) = 4
      A_IZ(6) = 1
      A_IZ(7) = 2
      A_IZ(8) = 3
      A_IZ(9) = 4
      A_IZ(10) = 1
      A_IZ(11) = 2
      A_IZ(12) = 3
      A_IZ(13) = 4
      A_IZ(14) = 1
      A_IZ(15) = 2
      A_IZ(16) = 3
      A_IZ(17) = 4
      A_IZ(18) = 1
      A_IZ(19) = 2
      A_IZ(20) = 3
      A_IZ(21) = 4
      A_IZ(22) = 1
      A_IZ(23) = 2
      A_IZ(24) = 3
      A_IZ(25) = 4
      A_IZ(26) = 1
      A_IZ(27) = 2
      A_IZ(28) = 3
      A_IZ(29) = 4
      A_IZ(30) = 1
      A_IZ(31) = 2
      A_IZ(32) = 3
      DO 114 IDX_K = 1, 2048
         A_DZ(IDX_K) = 1.0D0
  114 CONTINUE
      A_DZ(1) = 0.750000D0
      A_DZ(2) = -1.500000D0
      A_DZ(3) = 0.250000D0
      A_DZ(4) = -3.750000D0
      A_DZ(5) = 0.500000D0
      A_DZ(6) = -3.250000D0
      A_DZ(7) = 3.750000D0
      A_DZ(8) = -2.750000D0
      A_DZ(9) = -2.750000D0
      A_DZ(10) = 0.750000D0
      A_DZ(11) = -3.000000D0
      A_DZ(12) = -3.250000D0
      A_DZ(13) = 0.250000D0
      A_DZ(14) = -0.750000D0
      A_DZ(15) = 3.000000D0
      A_DZ(16) = 2.750000D0
      A_DZ(17) = 1.250000D0
      A_DZ(18) = -1.000000D0
      A_DZ(19) = -3.750000D0
      A_DZ(20) = -2.500000D0
      A_DZ(21) = -1.500000D0
      A_DZ(22) = 0.750000D0
      A_DZ(23) = -3.000000D0
      A_DZ(24) = -1.250000D0
      A_DZ(25) = -1.250000D0
      A_DZ(26) = 1.250000D0
      A_DZ(27) = 1.000000D0
      A_DZ(28) = 1.000000D0
      A_DZ(29) = 0.750000D0
      A_DZ(30) = 2.500000D0
      A_DZ(31) = 0.750000D0
      A_DZ(32) = -1.750000D0
      CALL MPY3P(A_Z, A_IZ, A_DZ)
      WRITE (6, 900) 2
      DO 115 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  115 CONTINUE
      DO 116 IDX_K = 1, 2048
         IF (A_DZ(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'DZ', IDX_K, A_DZ(IDX_K)
         END IF
  116 CONTINUE
      DO 117 IDX_K = 1, 2048
         IF (CMN_MPY3CP(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MPY3CP', IDX_K, CMN_MPY3CP(IDX_K)
         END IF
  117 CONTINUE
      DO 118 IDX_K = 1, 2048
         IF (CMN_MPY3TL(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MPY3TL', IDX_K, CMN_MPY3TL(IDX_K)
         END IF
  118 CONTINUE
C     ---- CASE 3 ----
      DO 119 IDX_K = 1, 2048
         CMN_MPY3CP(IDX_K) = 1
  119 CONTINUE
      CMN_MPY3CP(1) = 4
      CMN_MPY3CP(2) = 1
      CMN_MPY3CP(3) = 2
      CMN_MPY3CP(4) = 3
      CMN_MPY3CP(5) = 4
      CMN_MPY3CP(6) = 1
      CMN_MPY3CP(7) = 2
      CMN_MPY3CP(8) = 3
      CMN_MPY3CP(9) = 4
      CMN_MPY3CP(10) = 1
      CMN_MPY3CP(11) = 2
      CMN_MPY3CP(12) = 3
      CMN_MPY3CP(13) = 4
      CMN_MPY3CP(14) = 1
      CMN_MPY3CP(15) = 2
      CMN_MPY3CP(16) = 3
      DO 120 IDX_K = 1, 2048
         CMN_MPY3TL(IDX_K) = 1
  120 CONTINUE
      CMN_MPY3TL(1) = 4
      CMN_MPY3TL(2) = 1
      CMN_MPY3TL(3) = 2
      CMN_MPY3TL(4) = 3
      CMN_MPY3TL(5) = 4
      CMN_MPY3TL(6) = 1
      CMN_MPY3TL(7) = 2
      CMN_MPY3TL(8) = 3
      CMN_MPY3TL(9) = 4
      CMN_MPY3TL(10) = 1
      CMN_MPY3TL(11) = 2
      CMN_MPY3TL(12) = 3
      CMN_MPY3TL(13) = 4
      CMN_MPY3TL(14) = 1
      CMN_MPY3TL(15) = 2
      CMN_MPY3TL(16) = 3
      DO 121 IDX_K = 1, 2048
         A_Z(IDX_K) = 1.0E0
  121 CONTINUE
      A_Z(1) = -1.250000E0
      A_Z(2) = -2.750000E0
      A_Z(3) = -3.000000E0
      A_Z(4) = 1.250000E0
      A_Z(5) = 2.500000E0
      A_Z(6) = 0.250000E0
      A_Z(7) = 1.000000E0
      A_Z(8) = 0.500000E0
      A_Z(9) = -2.500000E0
      A_Z(10) = 0.750000E0
      A_Z(11) = 1.250000E0
      A_Z(12) = -0.250000E0
      A_Z(13) = -0.250000E0
      A_Z(14) = -1.750000E0
      A_Z(15) = -0.250000E0
      A_Z(16) = -0.750000E0
      A_Z(17) = 3.250000E0
      A_Z(18) = -1.000000E0
      A_Z(19) = 0.250000E0
      A_Z(20) = -2.500000E0
      A_Z(21) = 0.750000E0
      A_Z(22) = -1.500000E0
      A_Z(23) = 3.000000E0
      A_Z(24) = 0.500000E0
      A_Z(25) = -3.500000E0
      A_Z(26) = -3.000000E0
      A_Z(27) = -0.250000E0
      A_Z(28) = -3.250000E0
      A_Z(29) = 1.500000E0
      A_Z(30) = 1.500000E0
      A_Z(31) = 3.250000E0
      A_Z(32) = 1.500000E0
      DO 122 IDX_K = 1, 2048
         A_IZ(IDX_K) = 1
  122 CONTINUE
      A_IZ(1) = 3
      A_IZ(2) = 4
      A_IZ(3) = 1
      A_IZ(4) = 2
      A_IZ(5) = 3
      A_IZ(6) = 4
      A_IZ(7) = 1
      A_IZ(8) = 2
      A_IZ(9) = 3
      A_IZ(10) = 4
      A_IZ(11) = 1
      A_IZ(12) = 2
      A_IZ(13) = 3
      A_IZ(14) = 4
      A_IZ(15) = 1
      A_IZ(16) = 2
      A_IZ(17) = 3
      A_IZ(18) = 4
      A_IZ(19) = 1
      A_IZ(20) = 2
      A_IZ(21) = 3
      A_IZ(22) = 4
      A_IZ(23) = 1
      A_IZ(24) = 2
      A_IZ(25) = 3
      A_IZ(26) = 4
      A_IZ(27) = 1
      A_IZ(28) = 2
      A_IZ(29) = 3
      A_IZ(30) = 4
      A_IZ(31) = 1
      A_IZ(32) = 2
      DO 123 IDX_K = 1, 2048
         A_DZ(IDX_K) = 1.0D0
  123 CONTINUE
      A_DZ(1) = -3.750000D0
      A_DZ(2) = 1.000000D0
      A_DZ(3) = 1.750000D0
      A_DZ(4) = -1.000000D0
      A_DZ(5) = 1.750000D0
      A_DZ(6) = 2.500000D0
      A_DZ(7) = 3.500000D0
      A_DZ(8) = -0.250000D0
      A_DZ(9) = -3.000000D0
      A_DZ(10) = -1.250000D0
      A_DZ(11) = -0.500000D0
      A_DZ(12) = 2.750000D0
      A_DZ(13) = -0.750000D0
      A_DZ(14) = -2.000000D0
      A_DZ(15) = 2.250000D0
      A_DZ(16) = 1.500000D0
      A_DZ(17) = -1.750000D0
      A_DZ(18) = -3.750000D0
      A_DZ(19) = -2.250000D0
      A_DZ(20) = 0.250000D0
      A_DZ(21) = 3.500000D0
      A_DZ(22) = 0.500000D0
      A_DZ(23) = 2.250000D0
      A_DZ(24) = 1.000000D0
      A_DZ(25) = -3.000000D0
      A_DZ(26) = -3.250000D0
      A_DZ(27) = 1.500000D0
      A_DZ(28) = 3.750000D0
      A_DZ(29) = 1.750000D0
      A_DZ(30) = -1.750000D0
      A_DZ(31) = -2.500000D0
      A_DZ(32) = 2.000000D0
      CALL MPY3P(A_Z, A_IZ, A_DZ)
      WRITE (6, 900) 3
      DO 124 IDX_K = 1, 2048
         IF (A_Z(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'Z', IDX_K, A_Z(IDX_K)
         END IF
  124 CONTINUE
      DO 125 IDX_K = 1, 2048
         IF (A_DZ(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'DZ', IDX_K, A_DZ(IDX_K)
         END IF
  125 CONTINUE
      DO 126 IDX_K = 1, 2048
         IF (CMN_MPY3CP(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MPY3CP', IDX_K, CMN_MPY3CP(IDX_K)
         END IF
  126 CONTINUE
      DO 127 IDX_K = 1, 2048
         IF (CMN_MPY3TL(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MPY3TL', IDX_K, CMN_MPY3TL(IDX_K)
         END IF
  127 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
