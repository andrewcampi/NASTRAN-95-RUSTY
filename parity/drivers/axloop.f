      PROGRAM AXLODR
C     Auto-generated bit-exact parity driver for AXLOOP (Rusty Etch).
      INTEGER CMN_BLANK(2048)
      COMMON /BLANK/ CMN_BLANK
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
      INTEGER CMN_XMSSG(2048)
      COMMON /XMSSG/ CMN_XMSSG
      REAL A_BUF(50)
      INTEGER A_IBUF(50)
      REAL A_XX
      REAL A_YY
      REAL A_ZZ
      REAL A_HC1
      REAL A_HC2
      REAL A_HC3
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_BLANK(IDX_K) = 0
  101 CONTINUE
      CMN_BLANK(1) = 2
      CMN_BLANK(2) = 3
      CMN_BLANK(3) = 4
      CMN_BLANK(4) = 1
      CMN_BLANK(5) = 2
      CMN_BLANK(6) = 3
      CMN_BLANK(7) = 4
      CMN_BLANK(8) = 1
      CMN_BLANK(9) = 2
      CMN_BLANK(10) = 3
      CMN_BLANK(11) = 4
      CMN_BLANK(12) = 1
      CMN_BLANK(13) = 2
      CMN_BLANK(14) = 3
      CMN_BLANK(15) = 4
      CMN_BLANK(16) = 1
      DO 102 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  102 CONTINUE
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
      DO 103 IDX_K = 1, 2048
         CMN_XMSSG(IDX_K) = 0
  103 CONTINUE
      CMN_XMSSG(1) = 2
      CMN_XMSSG(2) = 3
      CMN_XMSSG(3) = 4
      CMN_XMSSG(4) = 1
      CMN_XMSSG(5) = 2
      CMN_XMSSG(6) = 3
      CMN_XMSSG(7) = 4
      CMN_XMSSG(8) = 1
      CMN_XMSSG(9) = 2
      CMN_XMSSG(10) = 3
      CMN_XMSSG(11) = 4
      CMN_XMSSG(12) = 1
      CMN_XMSSG(13) = 2
      CMN_XMSSG(14) = 3
      CMN_XMSSG(15) = 4
      CMN_XMSSG(16) = 1
      DO 104 IDX_K = 1, 50
         A_BUF(IDX_K) = 0.0E0
  104 CONTINUE
      A_BUF(1) = 1.000000E0
      A_BUF(2) = 3.500000E0
      A_BUF(3) = -1.250000E0
      A_BUF(4) = 0.250000E0
      A_BUF(5) = -1.250000E0
      A_BUF(6) = -1.500000E0
      A_BUF(7) = -0.500000E0
      A_BUF(8) = 0.750000E0
      A_BUF(9) = 3.750000E0
      A_BUF(10) = 1.750000E0
      A_BUF(11) = 0.250000E0
      A_BUF(12) = -3.000000E0
      A_BUF(13) = 3.750000E0
      A_BUF(14) = 2.500000E0
      A_BUF(15) = 0.250000E0
      A_BUF(16) = -2.750000E0
      A_BUF(17) = 0.750000E0
      A_BUF(18) = -0.250000E0
      A_BUF(19) = 3.500000E0
      A_BUF(20) = 1.250000E0
      A_BUF(21) = 0.250000E0
      A_BUF(22) = 3.000000E0
      A_BUF(23) = 1.250000E0
      A_BUF(24) = -1.250000E0
      A_BUF(25) = -2.500000E0
      A_BUF(26) = -3.000000E0
      A_BUF(27) = -2.750000E0
      A_BUF(28) = 3.250000E0
      A_BUF(29) = 0.750000E0
      A_BUF(30) = 1.750000E0
      A_BUF(31) = -1.500000E0
      A_BUF(32) = -2.250000E0
      DO 105 IDX_K = 1, 50
         A_IBUF(IDX_K) = 0
  105 CONTINUE
      A_IBUF(1) = 1
      A_IBUF(2) = 2
      A_IBUF(3) = 3
      A_IBUF(4) = 4
      A_IBUF(5) = 1
      A_IBUF(6) = 2
      A_IBUF(7) = 3
      A_IBUF(8) = 4
      A_IBUF(9) = 1
      A_IBUF(10) = 2
      A_IBUF(11) = 3
      A_IBUF(12) = 4
      A_IBUF(13) = 1
      A_IBUF(14) = 2
      A_IBUF(15) = 3
      A_IBUF(16) = 4
      A_IBUF(17) = 1
      A_IBUF(18) = 2
      A_IBUF(19) = 3
      A_IBUF(20) = 4
      A_IBUF(21) = 1
      A_IBUF(22) = 2
      A_IBUF(23) = 3
      A_IBUF(24) = 4
      A_IBUF(25) = 1
      A_IBUF(26) = 2
      A_IBUF(27) = 3
      A_IBUF(28) = 4
      A_IBUF(29) = 1
      A_IBUF(30) = 2
      A_IBUF(31) = 3
      A_IBUF(32) = 4
      A_XX = 0.500000E0
      A_YY = 1.250000E0
      A_ZZ = -0.750000E0
      A_HC1 = 1.500000E0
      A_HC2 = -3.250000E0
      A_HC3 = 0.750000E0
      CALL AXLOOP(A_BUF, A_IBUF, A_XX, A_YY, A_ZZ, A_HC1, A_HC2, A_HC3)
      WRITE (6, 900) 1
      WRITE (6, 908) 'HC1', 1, A_HC1
      WRITE (6, 908) 'HC2', 1, A_HC2
      WRITE (6, 908) 'HC3', 1, A_HC3
      DO 106 IDX_K = 1, 2048
         IF (CMN_BLANK(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BLANK', IDX_K, CMN_BLANK(IDX_K)
         END IF
  106 CONTINUE
      DO 107 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (CMN_XMSSG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XMSSG', IDX_K, CMN_XMSSG(IDX_K)
         END IF
  108 CONTINUE
C     ---- CASE 2 ----
      DO 109 IDX_K = 1, 2048
         CMN_BLANK(IDX_K) = 0
  109 CONTINUE
      CMN_BLANK(1) = 1
      CMN_BLANK(2) = 2
      CMN_BLANK(3) = 3
      CMN_BLANK(4) = 4
      CMN_BLANK(5) = 1
      CMN_BLANK(6) = 2
      CMN_BLANK(7) = 3
      CMN_BLANK(8) = 4
      CMN_BLANK(9) = 1
      CMN_BLANK(10) = 2
      CMN_BLANK(11) = 3
      CMN_BLANK(12) = 4
      CMN_BLANK(13) = 1
      CMN_BLANK(14) = 2
      CMN_BLANK(15) = 3
      CMN_BLANK(16) = 4
      DO 110 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  110 CONTINUE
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
      DO 111 IDX_K = 1, 2048
         CMN_XMSSG(IDX_K) = 0
  111 CONTINUE
      CMN_XMSSG(1) = 1
      CMN_XMSSG(2) = 2
      CMN_XMSSG(3) = 3
      CMN_XMSSG(4) = 4
      CMN_XMSSG(5) = 1
      CMN_XMSSG(6) = 2
      CMN_XMSSG(7) = 3
      CMN_XMSSG(8) = 4
      CMN_XMSSG(9) = 1
      CMN_XMSSG(10) = 2
      CMN_XMSSG(11) = 3
      CMN_XMSSG(12) = 4
      CMN_XMSSG(13) = 1
      CMN_XMSSG(14) = 2
      CMN_XMSSG(15) = 3
      CMN_XMSSG(16) = 4
      DO 112 IDX_K = 1, 50
         A_BUF(IDX_K) = 0.0E0
  112 CONTINUE
      A_BUF(1) = -3.000000E0
      A_BUF(2) = 0.500000E0
      A_BUF(3) = 1.500000E0
      A_BUF(4) = 3.000000E0
      A_BUF(5) = 3.250000E0
      A_BUF(6) = 3.250000E0
      A_BUF(7) = 2.250000E0
      A_BUF(8) = 1.000000E0
      A_BUF(9) = -2.750000E0
      A_BUF(10) = 3.000000E0
      A_BUF(11) = 2.750000E0
      A_BUF(12) = 3.750000E0
      A_BUF(13) = -1.000000E0
      A_BUF(14) = -3.250000E0
      A_BUF(15) = 2.250000E0
      A_BUF(16) = 3.000000E0
      A_BUF(17) = 2.000000E0
      A_BUF(18) = 3.250000E0
      A_BUF(19) = -3.000000E0
      A_BUF(20) = 0.500000E0
      A_BUF(21) = 0.500000E0
      A_BUF(22) = 2.500000E0
      A_BUF(23) = -0.500000E0
      A_BUF(24) = -3.750000E0
      A_BUF(25) = -1.250000E0
      A_BUF(26) = -1.500000E0
      A_BUF(27) = -0.250000E0
      A_BUF(28) = 3.750000E0
      A_BUF(29) = -3.750000E0
      A_BUF(30) = -2.250000E0
      A_BUF(31) = -3.000000E0
      A_BUF(32) = 3.500000E0
      DO 113 IDX_K = 1, 50
         A_IBUF(IDX_K) = 0
  113 CONTINUE
      A_IBUF(1) = 4
      A_IBUF(2) = 1
      A_IBUF(3) = 2
      A_IBUF(4) = 3
      A_IBUF(5) = 4
      A_IBUF(6) = 1
      A_IBUF(7) = 2
      A_IBUF(8) = 3
      A_IBUF(9) = 4
      A_IBUF(10) = 1
      A_IBUF(11) = 2
      A_IBUF(12) = 3
      A_IBUF(13) = 4
      A_IBUF(14) = 1
      A_IBUF(15) = 2
      A_IBUF(16) = 3
      A_IBUF(17) = 4
      A_IBUF(18) = 1
      A_IBUF(19) = 2
      A_IBUF(20) = 3
      A_IBUF(21) = 4
      A_IBUF(22) = 1
      A_IBUF(23) = 2
      A_IBUF(24) = 3
      A_IBUF(25) = 4
      A_IBUF(26) = 1
      A_IBUF(27) = 2
      A_IBUF(28) = 3
      A_IBUF(29) = 4
      A_IBUF(30) = 1
      A_IBUF(31) = 2
      A_IBUF(32) = 3
      A_XX = 3.750000E0
      A_YY = -3.500000E0
      A_ZZ = 1.250000E0
      A_HC1 = 2.750000E0
      A_HC2 = 1.500000E0
      A_HC3 = 0.750000E0
      CALL AXLOOP(A_BUF, A_IBUF, A_XX, A_YY, A_ZZ, A_HC1, A_HC2, A_HC3)
      WRITE (6, 900) 2
      WRITE (6, 908) 'HC1', 1, A_HC1
      WRITE (6, 908) 'HC2', 1, A_HC2
      WRITE (6, 908) 'HC3', 1, A_HC3
      DO 114 IDX_K = 1, 2048
         IF (CMN_BLANK(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BLANK', IDX_K, CMN_BLANK(IDX_K)
         END IF
  114 CONTINUE
      DO 115 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  115 CONTINUE
      DO 116 IDX_K = 1, 2048
         IF (CMN_XMSSG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XMSSG', IDX_K, CMN_XMSSG(IDX_K)
         END IF
  116 CONTINUE
C     ---- CASE 3 ----
      DO 117 IDX_K = 1, 2048
         CMN_BLANK(IDX_K) = 0
  117 CONTINUE
      CMN_BLANK(1) = 4
      CMN_BLANK(2) = 1
      CMN_BLANK(3) = 2
      CMN_BLANK(4) = 3
      CMN_BLANK(5) = 4
      CMN_BLANK(6) = 1
      CMN_BLANK(7) = 2
      CMN_BLANK(8) = 3
      CMN_BLANK(9) = 4
      CMN_BLANK(10) = 1
      CMN_BLANK(11) = 2
      CMN_BLANK(12) = 3
      CMN_BLANK(13) = 4
      CMN_BLANK(14) = 1
      CMN_BLANK(15) = 2
      CMN_BLANK(16) = 3
      DO 118 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  118 CONTINUE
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
      DO 119 IDX_K = 1, 2048
         CMN_XMSSG(IDX_K) = 0
  119 CONTINUE
      CMN_XMSSG(1) = 4
      CMN_XMSSG(2) = 1
      CMN_XMSSG(3) = 2
      CMN_XMSSG(4) = 3
      CMN_XMSSG(5) = 4
      CMN_XMSSG(6) = 1
      CMN_XMSSG(7) = 2
      CMN_XMSSG(8) = 3
      CMN_XMSSG(9) = 4
      CMN_XMSSG(10) = 1
      CMN_XMSSG(11) = 2
      CMN_XMSSG(12) = 3
      CMN_XMSSG(13) = 4
      CMN_XMSSG(14) = 1
      CMN_XMSSG(15) = 2
      CMN_XMSSG(16) = 3
      DO 120 IDX_K = 1, 50
         A_BUF(IDX_K) = 0.0E0
  120 CONTINUE
      A_BUF(1) = 0.750000E0
      A_BUF(2) = 3.750000E0
      A_BUF(3) = -2.500000E0
      A_BUF(4) = -2.000000E0
      A_BUF(5) = -1.500000E0
      A_BUF(6) = 3.250000E0
      A_BUF(7) = 0.250000E0
      A_BUF(8) = -2.750000E0
      A_BUF(9) = -2.000000E0
      A_BUF(10) = 3.750000E0
      A_BUF(11) = 2.750000E0
      A_BUF(12) = -2.500000E0
      A_BUF(13) = -0.250000E0
      A_BUF(14) = 0.500000E0
      A_BUF(15) = 2.000000E0
      A_BUF(16) = 1.000000E0
      A_BUF(17) = -3.250000E0
      A_BUF(18) = 2.500000E0
      A_BUF(19) = 1.750000E0
      A_BUF(20) = 1.750000E0
      A_BUF(21) = -0.750000E0
      A_BUF(22) = 0.250000E0
      A_BUF(23) = -1.750000E0
      A_BUF(24) = 3.500000E0
      A_BUF(25) = 0.250000E0
      A_BUF(26) = 0.250000E0
      A_BUF(27) = -3.000000E0
      A_BUF(28) = 0.750000E0
      A_BUF(29) = 0.250000E0
      A_BUF(30) = 2.750000E0
      A_BUF(31) = -0.250000E0
      A_BUF(32) = -0.500000E0
      DO 121 IDX_K = 1, 50
         A_IBUF(IDX_K) = 0
  121 CONTINUE
      A_IBUF(1) = 3
      A_IBUF(2) = 4
      A_IBUF(3) = 1
      A_IBUF(4) = 2
      A_IBUF(5) = 3
      A_IBUF(6) = 4
      A_IBUF(7) = 1
      A_IBUF(8) = 2
      A_IBUF(9) = 3
      A_IBUF(10) = 4
      A_IBUF(11) = 1
      A_IBUF(12) = 2
      A_IBUF(13) = 3
      A_IBUF(14) = 4
      A_IBUF(15) = 1
      A_IBUF(16) = 2
      A_IBUF(17) = 3
      A_IBUF(18) = 4
      A_IBUF(19) = 1
      A_IBUF(20) = 2
      A_IBUF(21) = 3
      A_IBUF(22) = 4
      A_IBUF(23) = 1
      A_IBUF(24) = 2
      A_IBUF(25) = 3
      A_IBUF(26) = 4
      A_IBUF(27) = 1
      A_IBUF(28) = 2
      A_IBUF(29) = 3
      A_IBUF(30) = 4
      A_IBUF(31) = 1
      A_IBUF(32) = 2
      A_XX = 0.500000E0
      A_YY = 3.500000E0
      A_ZZ = 3.500000E0
      A_HC1 = -0.750000E0
      A_HC2 = -2.250000E0
      A_HC3 = -2.250000E0
      CALL AXLOOP(A_BUF, A_IBUF, A_XX, A_YY, A_ZZ, A_HC1, A_HC2, A_HC3)
      WRITE (6, 900) 3
      WRITE (6, 908) 'HC1', 1, A_HC1
      WRITE (6, 908) 'HC2', 1, A_HC2
      WRITE (6, 908) 'HC3', 1, A_HC3
      DO 122 IDX_K = 1, 2048
         IF (CMN_BLANK(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BLANK', IDX_K, CMN_BLANK(IDX_K)
         END IF
  122 CONTINUE
      DO 123 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  123 CONTINUE
      DO 124 IDX_K = 1, 2048
         IF (CMN_XMSSG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XMSSG', IDX_K, CMN_XMSSG(IDX_K)
         END IF
  124 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
