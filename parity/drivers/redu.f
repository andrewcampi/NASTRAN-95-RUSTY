      PROGRAM REDUDR
C     Auto-generated bit-exact parity driver for REDU (Rusty Etch).
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
      INTEGER CMN_XMSSG(2048)
      COMMON /XMSSG/ CMN_XMSSG
      INTEGER A_CDATA(2048)
      INTEGER A_NX
      INTEGER A_IX(2048)
      INTEGER A_NAS
      INTEGER A_IAS(2048)
      INTEGER A_NVAR
      INTEGER A_VAR(2048)
      INTEGER A_IPRE
      INTEGER A_IER
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  101 CONTINUE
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
      DO 102 IDX_K = 1, 2048
         CMN_XMSSG(IDX_K) = 0
  102 CONTINUE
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
      DO 103 IDX_K = 1, 2048
         A_CDATA(IDX_K) = 0
  103 CONTINUE
      A_CDATA(1) = 1
      A_CDATA(2) = 2
      A_CDATA(3) = 3
      A_CDATA(4) = 4
      A_CDATA(5) = 1
      A_CDATA(6) = 2
      A_CDATA(7) = 3
      A_CDATA(8) = 4
      A_CDATA(9) = 1
      A_CDATA(10) = 2
      A_CDATA(11) = 3
      A_CDATA(12) = 4
      A_CDATA(13) = 1
      A_CDATA(14) = 2
      A_CDATA(15) = 3
      A_CDATA(16) = 4
      A_CDATA(17) = 1
      A_CDATA(18) = 2
      A_CDATA(19) = 3
      A_CDATA(20) = 4
      A_CDATA(21) = 1
      A_CDATA(22) = 2
      A_CDATA(23) = 3
      A_CDATA(24) = 4
      A_CDATA(25) = 1
      A_CDATA(26) = 2
      A_CDATA(27) = 3
      A_CDATA(28) = 4
      A_CDATA(29) = 1
      A_CDATA(30) = 2
      A_CDATA(31) = 3
      A_CDATA(32) = 4
      A_NX = 1
      DO 104 IDX_K = 1, 2048
         A_IX(IDX_K) = 0
  104 CONTINUE
      A_IX(1) = 1
      A_IX(2) = 2
      A_IX(3) = 3
      A_IX(4) = 4
      A_IX(5) = 1
      A_IX(6) = 2
      A_IX(7) = 3
      A_IX(8) = 4
      A_IX(9) = 1
      A_IX(10) = 2
      A_IX(11) = 3
      A_IX(12) = 4
      A_IX(13) = 1
      A_IX(14) = 2
      A_IX(15) = 3
      A_IX(16) = 4
      A_IX(17) = 1
      A_IX(18) = 2
      A_IX(19) = 3
      A_IX(20) = 4
      A_IX(21) = 1
      A_IX(22) = 2
      A_IX(23) = 3
      A_IX(24) = 4
      A_IX(25) = 1
      A_IX(26) = 2
      A_IX(27) = 3
      A_IX(28) = 4
      A_IX(29) = 1
      A_IX(30) = 2
      A_IX(31) = 3
      A_IX(32) = 4
      A_NAS = 3
      DO 105 IDX_K = 1, 2048
         A_IAS(IDX_K) = 0
  105 CONTINUE
      A_IAS(1) = 1
      A_IAS(2) = 2
      A_IAS(3) = 3
      A_IAS(4) = 4
      A_IAS(5) = 1
      A_IAS(6) = 2
      A_IAS(7) = 3
      A_IAS(8) = 4
      A_IAS(9) = 1
      A_IAS(10) = 2
      A_IAS(11) = 3
      A_IAS(12) = 4
      A_IAS(13) = 1
      A_IAS(14) = 2
      A_IAS(15) = 3
      A_IAS(16) = 4
      A_IAS(17) = 1
      A_IAS(18) = 2
      A_IAS(19) = 3
      A_IAS(20) = 4
      A_IAS(21) = 1
      A_IAS(22) = 2
      A_IAS(23) = 3
      A_IAS(24) = 4
      A_IAS(25) = 1
      A_IAS(26) = 2
      A_IAS(27) = 3
      A_IAS(28) = 4
      A_IAS(29) = 1
      A_IAS(30) = 2
      A_IAS(31) = 3
      A_IAS(32) = 4
      A_NVAR = 1
      DO 106 IDX_K = 1, 2048
         A_VAR(IDX_K) = 0
  106 CONTINUE
      A_VAR(1) = 1
      A_VAR(2) = 2
      A_VAR(3) = 3
      A_VAR(4) = 4
      A_VAR(5) = 1
      A_VAR(6) = 2
      A_VAR(7) = 3
      A_VAR(8) = 4
      A_VAR(9) = 1
      A_VAR(10) = 2
      A_VAR(11) = 3
      A_VAR(12) = 4
      A_VAR(13) = 1
      A_VAR(14) = 2
      A_VAR(15) = 3
      A_VAR(16) = 4
      A_VAR(17) = 1
      A_VAR(18) = 2
      A_VAR(19) = 3
      A_VAR(20) = 4
      A_VAR(21) = 1
      A_VAR(22) = 2
      A_VAR(23) = 3
      A_VAR(24) = 4
      A_VAR(25) = 1
      A_VAR(26) = 2
      A_VAR(27) = 3
      A_VAR(28) = 4
      A_VAR(29) = 1
      A_VAR(30) = 2
      A_VAR(31) = 3
      A_VAR(32) = 4
      A_IPRE = 1
      A_IER = 2
      CALL REDU(A_CDATA, A_NX, A_IX, A_NAS, A_IAS, A_NVAR, A_VAR, A_IPRE, A_IER)
      WRITE (6, 900) 1
      WRITE (6, 908) 'NAS', 1, A_NAS
      DO 107 IDX_K = 1, 2048
         IF (A_IAS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IAS', IDX_K, A_IAS(IDX_K)
         END IF
  107 CONTINUE
      WRITE (6, 908) 'NVAR', 1, A_NVAR
      DO 108 IDX_K = 1, 2048
         IF (A_VAR(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'VAR', IDX_K, A_VAR(IDX_K)
         END IF
  108 CONTINUE
      WRITE (6, 908) 'IPRE', 1, A_IPRE
      WRITE (6, 908) 'IER', 1, A_IER
      DO 109 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  109 CONTINUE
      DO 110 IDX_K = 1, 2048
         IF (CMN_XMSSG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XMSSG', IDX_K, CMN_XMSSG(IDX_K)
         END IF
  110 CONTINUE
C     ---- CASE 2 ----
      DO 111 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  111 CONTINUE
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
      DO 112 IDX_K = 1, 2048
         CMN_XMSSG(IDX_K) = 0
  112 CONTINUE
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
      DO 113 IDX_K = 1, 2048
         A_CDATA(IDX_K) = 0
  113 CONTINUE
      A_CDATA(1) = 4
      A_CDATA(2) = 1
      A_CDATA(3) = 2
      A_CDATA(4) = 3
      A_CDATA(5) = 4
      A_CDATA(6) = 1
      A_CDATA(7) = 2
      A_CDATA(8) = 3
      A_CDATA(9) = 4
      A_CDATA(10) = 1
      A_CDATA(11) = 2
      A_CDATA(12) = 3
      A_CDATA(13) = 4
      A_CDATA(14) = 1
      A_CDATA(15) = 2
      A_CDATA(16) = 3
      A_CDATA(17) = 4
      A_CDATA(18) = 1
      A_CDATA(19) = 2
      A_CDATA(20) = 3
      A_CDATA(21) = 4
      A_CDATA(22) = 1
      A_CDATA(23) = 2
      A_CDATA(24) = 3
      A_CDATA(25) = 4
      A_CDATA(26) = 1
      A_CDATA(27) = 2
      A_CDATA(28) = 3
      A_CDATA(29) = 4
      A_CDATA(30) = 1
      A_CDATA(31) = 2
      A_CDATA(32) = 3
      A_NX = 1
      DO 114 IDX_K = 1, 2048
         A_IX(IDX_K) = 0
  114 CONTINUE
      A_IX(1) = 4
      A_IX(2) = 1
      A_IX(3) = 2
      A_IX(4) = 3
      A_IX(5) = 4
      A_IX(6) = 1
      A_IX(7) = 2
      A_IX(8) = 3
      A_IX(9) = 4
      A_IX(10) = 1
      A_IX(11) = 2
      A_IX(12) = 3
      A_IX(13) = 4
      A_IX(14) = 1
      A_IX(15) = 2
      A_IX(16) = 3
      A_IX(17) = 4
      A_IX(18) = 1
      A_IX(19) = 2
      A_IX(20) = 3
      A_IX(21) = 4
      A_IX(22) = 1
      A_IX(23) = 2
      A_IX(24) = 3
      A_IX(25) = 4
      A_IX(26) = 1
      A_IX(27) = 2
      A_IX(28) = 3
      A_IX(29) = 4
      A_IX(30) = 1
      A_IX(31) = 2
      A_IX(32) = 3
      A_NAS = 1
      DO 115 IDX_K = 1, 2048
         A_IAS(IDX_K) = 0
  115 CONTINUE
      A_IAS(1) = 4
      A_IAS(2) = 1
      A_IAS(3) = 2
      A_IAS(4) = 3
      A_IAS(5) = 4
      A_IAS(6) = 1
      A_IAS(7) = 2
      A_IAS(8) = 3
      A_IAS(9) = 4
      A_IAS(10) = 1
      A_IAS(11) = 2
      A_IAS(12) = 3
      A_IAS(13) = 4
      A_IAS(14) = 1
      A_IAS(15) = 2
      A_IAS(16) = 3
      A_IAS(17) = 4
      A_IAS(18) = 1
      A_IAS(19) = 2
      A_IAS(20) = 3
      A_IAS(21) = 4
      A_IAS(22) = 1
      A_IAS(23) = 2
      A_IAS(24) = 3
      A_IAS(25) = 4
      A_IAS(26) = 1
      A_IAS(27) = 2
      A_IAS(28) = 3
      A_IAS(29) = 4
      A_IAS(30) = 1
      A_IAS(31) = 2
      A_IAS(32) = 3
      A_NVAR = 1
      DO 116 IDX_K = 1, 2048
         A_VAR(IDX_K) = 0
  116 CONTINUE
      A_VAR(1) = 4
      A_VAR(2) = 1
      A_VAR(3) = 2
      A_VAR(4) = 3
      A_VAR(5) = 4
      A_VAR(6) = 1
      A_VAR(7) = 2
      A_VAR(8) = 3
      A_VAR(9) = 4
      A_VAR(10) = 1
      A_VAR(11) = 2
      A_VAR(12) = 3
      A_VAR(13) = 4
      A_VAR(14) = 1
      A_VAR(15) = 2
      A_VAR(16) = 3
      A_VAR(17) = 4
      A_VAR(18) = 1
      A_VAR(19) = 2
      A_VAR(20) = 3
      A_VAR(21) = 4
      A_VAR(22) = 1
      A_VAR(23) = 2
      A_VAR(24) = 3
      A_VAR(25) = 4
      A_VAR(26) = 1
      A_VAR(27) = 2
      A_VAR(28) = 3
      A_VAR(29) = 4
      A_VAR(30) = 1
      A_VAR(31) = 2
      A_VAR(32) = 3
      A_IPRE = 2
      A_IER = 1
      CALL REDU(A_CDATA, A_NX, A_IX, A_NAS, A_IAS, A_NVAR, A_VAR, A_IPRE, A_IER)
      WRITE (6, 900) 2
      WRITE (6, 908) 'NAS', 1, A_NAS
      DO 117 IDX_K = 1, 2048
         IF (A_IAS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IAS', IDX_K, A_IAS(IDX_K)
         END IF
  117 CONTINUE
      WRITE (6, 908) 'NVAR', 1, A_NVAR
      DO 118 IDX_K = 1, 2048
         IF (A_VAR(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'VAR', IDX_K, A_VAR(IDX_K)
         END IF
  118 CONTINUE
      WRITE (6, 908) 'IPRE', 1, A_IPRE
      WRITE (6, 908) 'IER', 1, A_IER
      DO 119 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  119 CONTINUE
      DO 120 IDX_K = 1, 2048
         IF (CMN_XMSSG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XMSSG', IDX_K, CMN_XMSSG(IDX_K)
         END IF
  120 CONTINUE
C     ---- CASE 3 ----
      DO 121 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  121 CONTINUE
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
      DO 122 IDX_K = 1, 2048
         CMN_XMSSG(IDX_K) = 0
  122 CONTINUE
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
      DO 123 IDX_K = 1, 2048
         A_CDATA(IDX_K) = 0
  123 CONTINUE
      A_CDATA(1) = 3
      A_CDATA(2) = 4
      A_CDATA(3) = 1
      A_CDATA(4) = 2
      A_CDATA(5) = 3
      A_CDATA(6) = 4
      A_CDATA(7) = 1
      A_CDATA(8) = 2
      A_CDATA(9) = 3
      A_CDATA(10) = 4
      A_CDATA(11) = 1
      A_CDATA(12) = 2
      A_CDATA(13) = 3
      A_CDATA(14) = 4
      A_CDATA(15) = 1
      A_CDATA(16) = 2
      A_CDATA(17) = 3
      A_CDATA(18) = 4
      A_CDATA(19) = 1
      A_CDATA(20) = 2
      A_CDATA(21) = 3
      A_CDATA(22) = 4
      A_CDATA(23) = 1
      A_CDATA(24) = 2
      A_CDATA(25) = 3
      A_CDATA(26) = 4
      A_CDATA(27) = 1
      A_CDATA(28) = 2
      A_CDATA(29) = 3
      A_CDATA(30) = 4
      A_CDATA(31) = 1
      A_CDATA(32) = 2
      A_NX = 2
      DO 124 IDX_K = 1, 2048
         A_IX(IDX_K) = 0
  124 CONTINUE
      A_IX(1) = 3
      A_IX(2) = 4
      A_IX(3) = 1
      A_IX(4) = 2
      A_IX(5) = 3
      A_IX(6) = 4
      A_IX(7) = 1
      A_IX(8) = 2
      A_IX(9) = 3
      A_IX(10) = 4
      A_IX(11) = 1
      A_IX(12) = 2
      A_IX(13) = 3
      A_IX(14) = 4
      A_IX(15) = 1
      A_IX(16) = 2
      A_IX(17) = 3
      A_IX(18) = 4
      A_IX(19) = 1
      A_IX(20) = 2
      A_IX(21) = 3
      A_IX(22) = 4
      A_IX(23) = 1
      A_IX(24) = 2
      A_IX(25) = 3
      A_IX(26) = 4
      A_IX(27) = 1
      A_IX(28) = 2
      A_IX(29) = 3
      A_IX(30) = 4
      A_IX(31) = 1
      A_IX(32) = 2
      A_NAS = 1
      DO 125 IDX_K = 1, 2048
         A_IAS(IDX_K) = 0
  125 CONTINUE
      A_IAS(1) = 3
      A_IAS(2) = 4
      A_IAS(3) = 1
      A_IAS(4) = 2
      A_IAS(5) = 3
      A_IAS(6) = 4
      A_IAS(7) = 1
      A_IAS(8) = 2
      A_IAS(9) = 3
      A_IAS(10) = 4
      A_IAS(11) = 1
      A_IAS(12) = 2
      A_IAS(13) = 3
      A_IAS(14) = 4
      A_IAS(15) = 1
      A_IAS(16) = 2
      A_IAS(17) = 3
      A_IAS(18) = 4
      A_IAS(19) = 1
      A_IAS(20) = 2
      A_IAS(21) = 3
      A_IAS(22) = 4
      A_IAS(23) = 1
      A_IAS(24) = 2
      A_IAS(25) = 3
      A_IAS(26) = 4
      A_IAS(27) = 1
      A_IAS(28) = 2
      A_IAS(29) = 3
      A_IAS(30) = 4
      A_IAS(31) = 1
      A_IAS(32) = 2
      A_NVAR = 4
      DO 126 IDX_K = 1, 2048
         A_VAR(IDX_K) = 0
  126 CONTINUE
      A_VAR(1) = 3
      A_VAR(2) = 4
      A_VAR(3) = 1
      A_VAR(4) = 2
      A_VAR(5) = 3
      A_VAR(6) = 4
      A_VAR(7) = 1
      A_VAR(8) = 2
      A_VAR(9) = 3
      A_VAR(10) = 4
      A_VAR(11) = 1
      A_VAR(12) = 2
      A_VAR(13) = 3
      A_VAR(14) = 4
      A_VAR(15) = 1
      A_VAR(16) = 2
      A_VAR(17) = 3
      A_VAR(18) = 4
      A_VAR(19) = 1
      A_VAR(20) = 2
      A_VAR(21) = 3
      A_VAR(22) = 4
      A_VAR(23) = 1
      A_VAR(24) = 2
      A_VAR(25) = 3
      A_VAR(26) = 4
      A_VAR(27) = 1
      A_VAR(28) = 2
      A_VAR(29) = 3
      A_VAR(30) = 4
      A_VAR(31) = 1
      A_VAR(32) = 2
      A_IPRE = 1
      A_IER = 1
      CALL REDU(A_CDATA, A_NX, A_IX, A_NAS, A_IAS, A_NVAR, A_VAR, A_IPRE, A_IER)
      WRITE (6, 900) 3
      WRITE (6, 908) 'NAS', 1, A_NAS
      DO 127 IDX_K = 1, 2048
         IF (A_IAS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IAS', IDX_K, A_IAS(IDX_K)
         END IF
  127 CONTINUE
      WRITE (6, 908) 'NVAR', 1, A_NVAR
      DO 128 IDX_K = 1, 2048
         IF (A_VAR(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'VAR', IDX_K, A_VAR(IDX_K)
         END IF
  128 CONTINUE
      WRITE (6, 908) 'IPRE', 1, A_IPRE
      WRITE (6, 908) 'IER', 1, A_IER
      DO 129 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  129 CONTINUE
      DO 130 IDX_K = 1, 2048
         IF (CMN_XMSSG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XMSSG', IDX_K, CMN_XMSSG(IDX_K)
         END IF
  130 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
