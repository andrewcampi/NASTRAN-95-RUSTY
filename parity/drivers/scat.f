      PROGRAM SCATDR
C     Auto-generated bit-exact parity driver for SCAT (Rusty Etch).
      INTEGER CMN_BANDB(2048)
      COMMON /BANDB/ CMN_BANDB
      INTEGER CMN_BANDS(2048)
      COMMON /BANDS/ CMN_BANDS
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
      INTEGER A_KG(2048)
      INTEGER A_NCON
      INTEGER A_INV(2048)
      INTEGER A_II3
      INTEGER A_NORIG(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_BANDB(IDX_K) = 0
  101 CONTINUE
      CMN_BANDB(1) = 2
      CMN_BANDB(2) = 3
      CMN_BANDB(3) = 4
      CMN_BANDB(4) = 1
      CMN_BANDB(5) = 2
      CMN_BANDB(6) = 3
      CMN_BANDB(7) = 4
      CMN_BANDB(8) = 1
      CMN_BANDB(9) = 2
      CMN_BANDB(10) = 3
      CMN_BANDB(11) = 4
      CMN_BANDB(12) = 1
      CMN_BANDB(13) = 2
      CMN_BANDB(14) = 3
      CMN_BANDB(15) = 4
      CMN_BANDB(16) = 1
      DO 102 IDX_K = 1, 2048
         CMN_BANDS(IDX_K) = 0
  102 CONTINUE
      CMN_BANDS(1) = 2
      CMN_BANDS(2) = 3
      CMN_BANDS(3) = 4
      CMN_BANDS(4) = 1
      CMN_BANDS(5) = 2
      CMN_BANDS(6) = 3
      CMN_BANDS(7) = 4
      CMN_BANDS(8) = 1
      CMN_BANDS(9) = 2
      CMN_BANDS(10) = 3
      CMN_BANDS(11) = 4
      CMN_BANDS(12) = 1
      CMN_BANDS(13) = 2
      CMN_BANDS(14) = 3
      CMN_BANDS(15) = 4
      CMN_BANDS(16) = 1
      DO 103 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  103 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 30030011
      CMN_SYSTEM(47) = 40060022
      CMN_SYSTEM(48) = 50090030
      CMN_SYSTEM(49) = 20120041
      CMN_SYSTEM(50) = 30150002
      CMN_SYSTEM(51) = 40180010
      CMN_SYSTEM(52) = 50210021
      CMN_SYSTEM(53) = 20240032
      CMN_SYSTEM(54) = 30270040
      DO 104 IDX_K = 1, 2048
         A_KG(IDX_K) = 0
  104 CONTINUE
      A_KG(1) = 1
      A_KG(2) = 2
      A_KG(3) = 3
      A_KG(4) = 4
      A_KG(5) = 1
      A_KG(6) = 2
      A_KG(7) = 3
      A_KG(8) = 4
      A_KG(9) = 1
      A_KG(10) = 2
      A_KG(11) = 3
      A_KG(12) = 4
      A_KG(13) = 1
      A_KG(14) = 2
      A_KG(15) = 3
      A_KG(16) = 4
      A_KG(17) = 1
      A_KG(18) = 2
      A_KG(19) = 3
      A_KG(20) = 4
      A_KG(21) = 1
      A_KG(22) = 2
      A_KG(23) = 3
      A_KG(24) = 4
      A_KG(25) = 1
      A_KG(26) = 2
      A_KG(27) = 3
      A_KG(28) = 4
      A_KG(29) = 1
      A_KG(30) = 2
      A_KG(31) = 3
      A_KG(32) = 4
      A_NCON = 3
      DO 105 IDX_K = 1, 2048
         A_INV(IDX_K) = 0
  105 CONTINUE
      A_INV(1) = 1
      A_INV(2) = 2
      A_INV(3) = 3
      A_INV(4) = 4
      A_INV(5) = 1
      A_INV(6) = 2
      A_INV(7) = 3
      A_INV(8) = 4
      A_INV(9) = 1
      A_INV(10) = 2
      A_INV(11) = 3
      A_INV(12) = 4
      A_INV(13) = 1
      A_INV(14) = 2
      A_INV(15) = 3
      A_INV(16) = 4
      A_INV(17) = 1
      A_INV(18) = 2
      A_INV(19) = 3
      A_INV(20) = 4
      A_INV(21) = 1
      A_INV(22) = 2
      A_INV(23) = 3
      A_INV(24) = 4
      A_INV(25) = 1
      A_INV(26) = 2
      A_INV(27) = 3
      A_INV(28) = 4
      A_INV(29) = 1
      A_INV(30) = 2
      A_INV(31) = 3
      A_INV(32) = 4
      A_II3 = 4
      DO 106 IDX_K = 1, 2048
         A_NORIG(IDX_K) = 0
  106 CONTINUE
      A_NORIG(1) = 1
      A_NORIG(2) = 2
      A_NORIG(3) = 3
      A_NORIG(4) = 4
      A_NORIG(5) = 1
      A_NORIG(6) = 2
      A_NORIG(7) = 3
      A_NORIG(8) = 4
      A_NORIG(9) = 1
      A_NORIG(10) = 2
      A_NORIG(11) = 3
      A_NORIG(12) = 4
      A_NORIG(13) = 1
      A_NORIG(14) = 2
      A_NORIG(15) = 3
      A_NORIG(16) = 4
      A_NORIG(17) = 1
      A_NORIG(18) = 2
      A_NORIG(19) = 3
      A_NORIG(20) = 4
      A_NORIG(21) = 1
      A_NORIG(22) = 2
      A_NORIG(23) = 3
      A_NORIG(24) = 4
      A_NORIG(25) = 1
      A_NORIG(26) = 2
      A_NORIG(27) = 3
      A_NORIG(28) = 4
      A_NORIG(29) = 1
      A_NORIG(30) = 2
      A_NORIG(31) = 3
      A_NORIG(32) = 4
      CALL SCAT(A_KG, A_NCON, A_INV, A_II3, A_NORIG)
      WRITE (6, 900) 1
      DO 107 IDX_K = 1, 2048
         IF (A_KG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'KG', IDX_K, A_KG(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (A_INV(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'INV', IDX_K, A_INV(IDX_K)
         END IF
  108 CONTINUE
      DO 109 IDX_K = 1, 2048
         IF (A_NORIG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NORIG', IDX_K, A_NORIG(IDX_K)
         END IF
  109 CONTINUE
      DO 110 IDX_K = 1, 2048
         IF (CMN_BANDB(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDB', IDX_K, CMN_BANDB(IDX_K)
         END IF
  110 CONTINUE
      DO 111 IDX_K = 1, 2048
         IF (CMN_BANDS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDS', IDX_K, CMN_BANDS(IDX_K)
         END IF
  111 CONTINUE
      DO 112 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  112 CONTINUE
C     ---- CASE 2 ----
      DO 113 IDX_K = 1, 2048
         CMN_BANDB(IDX_K) = 0
  113 CONTINUE
      CMN_BANDB(1) = 1
      CMN_BANDB(2) = 2
      CMN_BANDB(3) = 3
      CMN_BANDB(4) = 4
      CMN_BANDB(5) = 1
      CMN_BANDB(6) = 2
      CMN_BANDB(7) = 3
      CMN_BANDB(8) = 4
      CMN_BANDB(9) = 1
      CMN_BANDB(10) = 2
      CMN_BANDB(11) = 3
      CMN_BANDB(12) = 4
      CMN_BANDB(13) = 1
      CMN_BANDB(14) = 2
      CMN_BANDB(15) = 3
      CMN_BANDB(16) = 4
      DO 114 IDX_K = 1, 2048
         CMN_BANDS(IDX_K) = 0
  114 CONTINUE
      CMN_BANDS(1) = 1
      CMN_BANDS(2) = 2
      CMN_BANDS(3) = 3
      CMN_BANDS(4) = 4
      CMN_BANDS(5) = 1
      CMN_BANDS(6) = 2
      CMN_BANDS(7) = 3
      CMN_BANDS(8) = 4
      CMN_BANDS(9) = 1
      CMN_BANDS(10) = 2
      CMN_BANDS(11) = 3
      CMN_BANDS(12) = 4
      CMN_BANDS(13) = 1
      CMN_BANDS(14) = 2
      CMN_BANDS(15) = 3
      CMN_BANDS(16) = 4
      DO 115 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  115 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 40030021
      CMN_SYSTEM(47) = 50060032
      CMN_SYSTEM(48) = 20090040
      CMN_SYSTEM(49) = 30120001
      CMN_SYSTEM(50) = 40150012
      CMN_SYSTEM(51) = 50180020
      CMN_SYSTEM(52) = 20210031
      CMN_SYSTEM(53) = 30240042
      CMN_SYSTEM(54) = 40270000
      DO 116 IDX_K = 1, 2048
         A_KG(IDX_K) = 0
  116 CONTINUE
      A_KG(1) = 4
      A_KG(2) = 1
      A_KG(3) = 2
      A_KG(4) = 3
      A_KG(5) = 4
      A_KG(6) = 1
      A_KG(7) = 2
      A_KG(8) = 3
      A_KG(9) = 4
      A_KG(10) = 1
      A_KG(11) = 2
      A_KG(12) = 3
      A_KG(13) = 4
      A_KG(14) = 1
      A_KG(15) = 2
      A_KG(16) = 3
      A_KG(17) = 4
      A_KG(18) = 1
      A_KG(19) = 2
      A_KG(20) = 3
      A_KG(21) = 4
      A_KG(22) = 1
      A_KG(23) = 2
      A_KG(24) = 3
      A_KG(25) = 4
      A_KG(26) = 1
      A_KG(27) = 2
      A_KG(28) = 3
      A_KG(29) = 4
      A_KG(30) = 1
      A_KG(31) = 2
      A_KG(32) = 3
      A_NCON = 1
      DO 117 IDX_K = 1, 2048
         A_INV(IDX_K) = 0
  117 CONTINUE
      A_INV(1) = 4
      A_INV(2) = 1
      A_INV(3) = 2
      A_INV(4) = 3
      A_INV(5) = 4
      A_INV(6) = 1
      A_INV(7) = 2
      A_INV(8) = 3
      A_INV(9) = 4
      A_INV(10) = 1
      A_INV(11) = 2
      A_INV(12) = 3
      A_INV(13) = 4
      A_INV(14) = 1
      A_INV(15) = 2
      A_INV(16) = 3
      A_INV(17) = 4
      A_INV(18) = 1
      A_INV(19) = 2
      A_INV(20) = 3
      A_INV(21) = 4
      A_INV(22) = 1
      A_INV(23) = 2
      A_INV(24) = 3
      A_INV(25) = 4
      A_INV(26) = 1
      A_INV(27) = 2
      A_INV(28) = 3
      A_INV(29) = 4
      A_INV(30) = 1
      A_INV(31) = 2
      A_INV(32) = 3
      A_II3 = 1
      DO 118 IDX_K = 1, 2048
         A_NORIG(IDX_K) = 0
  118 CONTINUE
      A_NORIG(1) = 4
      A_NORIG(2) = 1
      A_NORIG(3) = 2
      A_NORIG(4) = 3
      A_NORIG(5) = 4
      A_NORIG(6) = 1
      A_NORIG(7) = 2
      A_NORIG(8) = 3
      A_NORIG(9) = 4
      A_NORIG(10) = 1
      A_NORIG(11) = 2
      A_NORIG(12) = 3
      A_NORIG(13) = 4
      A_NORIG(14) = 1
      A_NORIG(15) = 2
      A_NORIG(16) = 3
      A_NORIG(17) = 4
      A_NORIG(18) = 1
      A_NORIG(19) = 2
      A_NORIG(20) = 3
      A_NORIG(21) = 4
      A_NORIG(22) = 1
      A_NORIG(23) = 2
      A_NORIG(24) = 3
      A_NORIG(25) = 4
      A_NORIG(26) = 1
      A_NORIG(27) = 2
      A_NORIG(28) = 3
      A_NORIG(29) = 4
      A_NORIG(30) = 1
      A_NORIG(31) = 2
      A_NORIG(32) = 3
      CALL SCAT(A_KG, A_NCON, A_INV, A_II3, A_NORIG)
      WRITE (6, 900) 2
      DO 119 IDX_K = 1, 2048
         IF (A_KG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'KG', IDX_K, A_KG(IDX_K)
         END IF
  119 CONTINUE
      DO 120 IDX_K = 1, 2048
         IF (A_INV(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'INV', IDX_K, A_INV(IDX_K)
         END IF
  120 CONTINUE
      DO 121 IDX_K = 1, 2048
         IF (A_NORIG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NORIG', IDX_K, A_NORIG(IDX_K)
         END IF
  121 CONTINUE
      DO 122 IDX_K = 1, 2048
         IF (CMN_BANDB(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDB', IDX_K, CMN_BANDB(IDX_K)
         END IF
  122 CONTINUE
      DO 123 IDX_K = 1, 2048
         IF (CMN_BANDS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDS', IDX_K, CMN_BANDS(IDX_K)
         END IF
  123 CONTINUE
      DO 124 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  124 CONTINUE
C     ---- CASE 3 ----
      DO 125 IDX_K = 1, 2048
         CMN_BANDB(IDX_K) = 0
  125 CONTINUE
      CMN_BANDB(1) = 4
      CMN_BANDB(2) = 1
      CMN_BANDB(3) = 2
      CMN_BANDB(4) = 3
      CMN_BANDB(5) = 4
      CMN_BANDB(6) = 1
      CMN_BANDB(7) = 2
      CMN_BANDB(8) = 3
      CMN_BANDB(9) = 4
      CMN_BANDB(10) = 1
      CMN_BANDB(11) = 2
      CMN_BANDB(12) = 3
      CMN_BANDB(13) = 4
      CMN_BANDB(14) = 1
      CMN_BANDB(15) = 2
      CMN_BANDB(16) = 3
      DO 126 IDX_K = 1, 2048
         CMN_BANDS(IDX_K) = 0
  126 CONTINUE
      CMN_BANDS(1) = 4
      CMN_BANDS(2) = 1
      CMN_BANDS(3) = 2
      CMN_BANDS(4) = 3
      CMN_BANDS(5) = 4
      CMN_BANDS(6) = 1
      CMN_BANDS(7) = 2
      CMN_BANDS(8) = 3
      CMN_BANDS(9) = 4
      CMN_BANDS(10) = 1
      CMN_BANDS(11) = 2
      CMN_BANDS(12) = 3
      CMN_BANDS(13) = 4
      CMN_BANDS(14) = 1
      CMN_BANDS(15) = 2
      CMN_BANDS(16) = 3
      DO 127 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  127 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 50030031
      CMN_SYSTEM(47) = 20060042
      CMN_SYSTEM(48) = 30090000
      CMN_SYSTEM(49) = 40120011
      CMN_SYSTEM(50) = 50150022
      CMN_SYSTEM(51) = 20180030
      CMN_SYSTEM(52) = 30210041
      CMN_SYSTEM(53) = 40240002
      CMN_SYSTEM(54) = 50270010
      DO 128 IDX_K = 1, 2048
         A_KG(IDX_K) = 0
  128 CONTINUE
      A_KG(1) = 3
      A_KG(2) = 4
      A_KG(3) = 1
      A_KG(4) = 2
      A_KG(5) = 3
      A_KG(6) = 4
      A_KG(7) = 1
      A_KG(8) = 2
      A_KG(9) = 3
      A_KG(10) = 4
      A_KG(11) = 1
      A_KG(12) = 2
      A_KG(13) = 3
      A_KG(14) = 4
      A_KG(15) = 1
      A_KG(16) = 2
      A_KG(17) = 3
      A_KG(18) = 4
      A_KG(19) = 1
      A_KG(20) = 2
      A_KG(21) = 3
      A_KG(22) = 4
      A_KG(23) = 1
      A_KG(24) = 2
      A_KG(25) = 3
      A_KG(26) = 4
      A_KG(27) = 1
      A_KG(28) = 2
      A_KG(29) = 3
      A_KG(30) = 4
      A_KG(31) = 1
      A_KG(32) = 2
      A_NCON = 2
      DO 129 IDX_K = 1, 2048
         A_INV(IDX_K) = 0
  129 CONTINUE
      A_INV(1) = 3
      A_INV(2) = 4
      A_INV(3) = 1
      A_INV(4) = 2
      A_INV(5) = 3
      A_INV(6) = 4
      A_INV(7) = 1
      A_INV(8) = 2
      A_INV(9) = 3
      A_INV(10) = 4
      A_INV(11) = 1
      A_INV(12) = 2
      A_INV(13) = 3
      A_INV(14) = 4
      A_INV(15) = 1
      A_INV(16) = 2
      A_INV(17) = 3
      A_INV(18) = 4
      A_INV(19) = 1
      A_INV(20) = 2
      A_INV(21) = 3
      A_INV(22) = 4
      A_INV(23) = 1
      A_INV(24) = 2
      A_INV(25) = 3
      A_INV(26) = 4
      A_INV(27) = 1
      A_INV(28) = 2
      A_INV(29) = 3
      A_INV(30) = 4
      A_INV(31) = 1
      A_INV(32) = 2
      A_II3 = 3
      DO 130 IDX_K = 1, 2048
         A_NORIG(IDX_K) = 0
  130 CONTINUE
      A_NORIG(1) = 3
      A_NORIG(2) = 4
      A_NORIG(3) = 1
      A_NORIG(4) = 2
      A_NORIG(5) = 3
      A_NORIG(6) = 4
      A_NORIG(7) = 1
      A_NORIG(8) = 2
      A_NORIG(9) = 3
      A_NORIG(10) = 4
      A_NORIG(11) = 1
      A_NORIG(12) = 2
      A_NORIG(13) = 3
      A_NORIG(14) = 4
      A_NORIG(15) = 1
      A_NORIG(16) = 2
      A_NORIG(17) = 3
      A_NORIG(18) = 4
      A_NORIG(19) = 1
      A_NORIG(20) = 2
      A_NORIG(21) = 3
      A_NORIG(22) = 4
      A_NORIG(23) = 1
      A_NORIG(24) = 2
      A_NORIG(25) = 3
      A_NORIG(26) = 4
      A_NORIG(27) = 1
      A_NORIG(28) = 2
      A_NORIG(29) = 3
      A_NORIG(30) = 4
      A_NORIG(31) = 1
      A_NORIG(32) = 2
      CALL SCAT(A_KG, A_NCON, A_INV, A_II3, A_NORIG)
      WRITE (6, 900) 3
      DO 131 IDX_K = 1, 2048
         IF (A_KG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'KG', IDX_K, A_KG(IDX_K)
         END IF
  131 CONTINUE
      DO 132 IDX_K = 1, 2048
         IF (A_INV(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'INV', IDX_K, A_INV(IDX_K)
         END IF
  132 CONTINUE
      DO 133 IDX_K = 1, 2048
         IF (A_NORIG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NORIG', IDX_K, A_NORIG(IDX_K)
         END IF
  133 CONTINUE
      DO 134 IDX_K = 1, 2048
         IF (CMN_BANDB(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDB', IDX_K, CMN_BANDB(IDX_K)
         END IF
  134 CONTINUE
      DO 135 IDX_K = 1, 2048
         IF (CMN_BANDS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDS', IDX_K, CMN_BANDS(IDX_K)
         END IF
  135 CONTINUE
      DO 136 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  136 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
